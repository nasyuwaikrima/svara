//! Perakit dan penulis ELF64 internal.
//!
//! Sejak F2, backend natif tidak lagi memanggil `as` maupun `ld`. Modul ini
//! menerjemahkan assembly x86-64 hasil codegen (subset AT&T yang dihasilkan
//! sendiri) menjadi kode mesin, lalu membungkusnya dalam berkas ELF64 statis
//! yang deterministik.
//!
//! Tata letak ELF sengaja sederhana dan tetap:
//!
//! - satu segmen `PT_LOAD` yang dapat dibaca, ditulis, dan dieksekusi;
//! - header ELF + satu program header di awal berkas;
//! - `.text` dan `.rodata` mengikuti setelah header;
//! - `.bss` tidak menempati berkas, hanya memori yang dinolkan kernel.
//!
//! Karena hanya ada satu segmen, alamat virtual sebuah label sama dengan
//! `SVARA_VADDR + offset_berkas`. Relokasi relatif (lompatan, panggilan, dan
//! `%rip`) dihitung dari selisih alamat tersebut, sehingga hasilnya stabil
//! lintas mesin.

use crate::diagnostik::Galat;
use std::collections::HashMap;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

/// Alamat virtual dasar biner natif.
const SVARA_VADDR: u64 = 0x40_0000;
/// Ukuran satu halaman memori.
const HALAMAN: u64 = 0x1000;

/// Perakit assembly Svara menjadi biner ELF64 langsung.
pub(super) fn rakit(asm: &str, keluaran: &Path) -> Result<(), Galat> {
    let berkas = Perakit::baru().susun(asm)?;
    fs::write(keluaran, berkas).map_err(|e| {
        Galat::kompilasi(format!(
            "gagal menulis biner '{}': {}",
            keluaran.display(),
            e
        ))
    })?;
    if let Ok(metadata) = fs::metadata(keluaran) {
        let mut izin = metadata.permissions();
        izin.set_mode(0o755);
        let _ = fs::set_permissions(keluaran, izin);
    }
    Ok(())
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Bagian {
    Teks,
    Rodata,
    Bss,
    Abaikan,
}

#[derive(Clone, Debug)]
struct Reg {
    kode: u8,
    ukuran: u8,
}

#[derive(Clone, Debug)]
enum Operand {
    Segera(i64),
    Reg(Reg),
    Mem(Mem),
    Simbol(String),
}

#[derive(Clone, Debug, Default)]
struct Mem {
    disp: i64,
    dasar: Option<Reg>,
    indeks: Option<Reg>,
    skala: u8,
    rip: bool,
    simbol: Option<String>,
}

#[derive(Clone, Copy)]
enum JenisRelokasi {
    /// Displacement relatif 32-bit dari akhir field (dipakai `jmp`/`call`/`jcc`).
    Rel32,
    /// Displacement `%rip` 32-bit dari akhir field.
    Rip32,
}

#[derive(Clone)]
struct Relokasi {
    bagian: Bagian,
    posisi: usize,
    simbol: String,
    jenis: JenisRelokasi,
}

#[derive(Default)]
struct Rex {
    w: bool,
    r: bool,
    x: bool,
    b: bool,
    paksa: bool,
}

impl Rex {
    fn byte(&self) -> Option<u8> {
        if self.w || self.r || self.x || self.b || self.paksa {
            Some(
                0x40 | ((self.w as u8) << 3)
                    | ((self.r as u8) << 2)
                    | ((self.x as u8) << 1)
                    | (self.b as u8),
            )
        } else {
            None
        }
    }
}

struct Perakit {
    teks: Vec<u8>,
    rodata: Vec<u8>,
    ukuran_bss: usize,
    label: HashMap<String, (Bagian, usize)>,
    relokasi: Vec<Relokasi>,
    bagian: Bagian,
}

impl Perakit {
    fn baru() -> Self {
        Self {
            teks: Vec::new(),
            rodata: Vec::new(),
            ukuran_bss: 0,
            label: HashMap::new(),
            relokasi: Vec::new(),
            bagian: Bagian::Teks,
        }
    }

    fn susun(mut self, asm: &str) -> Result<Vec<u8>, Galat> {
        for (nomor, baris) in asm.lines().enumerate() {
            let nomor = nomor + 1;
            let isi = baris.split('#').next().unwrap_or("").trim();
            if isi.is_empty() {
                continue;
            }
            self.proses_baris(isi, nomor)?;
        }
        self.bentuk_berkas()
    }

    fn posisi_sekarang(&self) -> usize {
        match self.bagian {
            Bagian::Teks => self.teks.len(),
            Bagian::Rodata => self.rodata.len(),
            Bagian::Bss => self.ukuran_bss,
            Bagian::Abaikan => 0,
        }
    }

    fn proses_baris(&mut self, isi: &str, nomor: usize) -> Result<(), Galat> {
        if let Some(label) = isi.strip_suffix(':') {
            let label = label.trim();
            if label.is_empty() {
                return Err(self.galat(nomor, "label kosong"));
            }
            if !label.contains(char::is_whitespace) {
                let posisi = self.posisi_sekarang();
                self.label.insert(label.to_string(), (self.bagian, posisi));
                return Ok(());
            }
        }
        if let Some(sisa) = isi.strip_prefix('.') {
            return self.proses_direktif(sisa, nomor);
        }
        // Label yang diikuti instruksi pada baris yang sama (`label: instr`).
        if let Some((label, sisa)) = isi.split_once(':')
            && !label.trim().is_empty()
            && !label.trim().contains(' ')
        {
            let posisi = self.posisi_sekarang();
            self.label
                .insert(label.trim().to_string(), (self.bagian, posisi));
            return self.proses_baris(sisa.trim(), nomor);
        }
        self.proses_instruksi(isi, nomor)
    }

    fn proses_direktif(&mut self, sisa: &str, nomor: usize) -> Result<(), Galat> {
        let mut bagian = sisa.split_whitespace();
        let nama = bagian.next().unwrap_or("");
        match nama {
            "text" => self.bagian = Bagian::Teks,
            "data" => self.bagian = Bagian::Rodata,
            "section" => {
                let target = bagian.next().unwrap_or("");
                self.bagian = match target {
                    ".rodata" | ".data" => Bagian::Rodata,
                    ".bss" => Bagian::Bss,
                    ".text" => Bagian::Teks,
                    _ => Bagian::Abaikan,
                };
            }
            "global" => {}
            "align" => {
                let nilai = bagian.next().unwrap_or("");
                let batas = parse_angka(nilai)
                    .ok_or_else(|| self.galat(nomor, format!("align '{}' tidak valid", nilai)))?
                    as usize;
                self.sejajarkan(batas.max(1));
            }
            "byte" => {
                let daftar = sisa[nama.len()..].trim();
                for item in daftar.split(',') {
                    let item = item.trim();
                    if item.is_empty() {
                        continue;
                    }
                    let nilai = parse_angka(item)
                        .ok_or_else(|| self.galat(nomor, format!("byte '{}' tidak valid", item)))?;
                    self.tulis_byte(nilai as u8);
                }
            }
            "quad" => {
                let daftar = sisa[nama.len()..].trim();
                for item in daftar.split(',') {
                    let item = item.trim();
                    if item.is_empty() {
                        continue;
                    }
                    let nilai = parse_angka(item)
                        .ok_or_else(|| self.galat(nomor, format!("quad '{}' tidak valid", item)))?;
                    self.tulis_quad(nilai as u64);
                }
            }
            "skip" | "zero" => {
                let nilai = bagian.next().unwrap_or("");
                let ukuran = parse_angka(nilai)
                    .ok_or_else(|| self.galat(nomor, format!("skip '{}' tidak valid", nilai)))?
                    as usize;
                match self.bagian {
                    Bagian::Bss => self.ukuran_bss += ukuran,
                    Bagian::Teks | Bagian::Rodata => {
                        for _ in 0..ukuran {
                            self.tulis_byte(0);
                        }
                    }
                    Bagian::Abaikan => {}
                }
            }
            "p2align" => {}
            lain => {
                return Err(self.galat(nomor, format!("direktif '.{}' belum didukung", lain)));
            }
        }
        Ok(())
    }

    fn sejajarkan(&mut self, batas: usize) {
        let posisi = self.posisi_sekarang();
        let sisa = posisi % batas;
        if sisa == 0 {
            return;
        }
        let isi = batas - sisa;
        let pengisi = if self.bagian == Bagian::Teks {
            0x90
        } else {
            0x00
        };
        match self.bagian {
            Bagian::Teks | Bagian::Rodata => {
                for _ in 0..isi {
                    self.tulis_byte(pengisi);
                }
            }
            Bagian::Bss => self.ukuran_bss += isi,
            Bagian::Abaikan => {}
        }
    }

    fn tulis_byte(&mut self, nilai: u8) {
        match self.bagian {
            Bagian::Teks => self.teks.push(nilai),
            Bagian::Rodata => self.rodata.push(nilai),
            Bagian::Bss | Bagian::Abaikan => {}
        }
    }

    fn tulis_quad(&mut self, nilai: u64) {
        for byte in nilai.to_le_bytes() {
            self.tulis_byte(byte);
        }
    }

    fn lampirkan(&mut self, byte: &[u8]) {
        match self.bagian {
            Bagian::Teks => self.teks.extend_from_slice(byte),
            Bagian::Rodata => self.rodata.extend_from_slice(byte),
            Bagian::Bss | Bagian::Abaikan => {}
        }
    }

    fn proses_instruksi(&mut self, baris: &str, nomor: usize) -> Result<(), Galat> {
        let (mnemonic, sisa) = match baris.split_once(char::is_whitespace) {
            Some((m, s)) => (m, s.trim()),
            None => (baris, ""),
        };
        if mnemonic == "rep" {
            let (sub, _) = match sisa.split_once(char::is_whitespace) {
                Some((m, s)) => (m, s.trim()),
                None => (sisa, ""),
            };
            return self.proses_rep(sub, nomor);
        }
        let operand = urai_operand(sisa).map_err(|e| self.galat(nomor, e))?;
        let mut kode = Vec::new();
        let mut rex = Rex::default();
        let rel_sementara = self.encode(mnemonic, &operand, &mut kode, &mut rex, nomor)?;

        let mut hasil = Vec::with_capacity(kode.len() + 1);
        if let Some(byte) = rex.byte() {
            hasil.push(byte);
        }
        let awalan = hasil.len();
        hasil.extend_from_slice(&kode);
        let dasar = self.posisi_sekarang();
        let bagian = self.bagian;
        self.lampirkan(&hasil);
        for (posisi, simbol, jenis) in rel_sementara {
            self.relokasi.push(Relokasi {
                bagian,
                posisi: dasar + awalan + posisi,
                simbol,
                jenis,
            });
        }
        Ok(())
    }

    fn proses_rep(&mut self, sub: &str, nomor: usize) -> Result<(), Galat> {
        let mut kode = Vec::new();
        let mut rex = Rex::default();
        match sub {
            "movsb" => kode.extend_from_slice(&[0xa4]),
            "movsq" => {
                rex.w = true;
                kode.extend_from_slice(&[0xa5]);
            }
            "stosb" => kode.extend_from_slice(&[0xaa]),
            "stosq" => {
                rex.w = true;
                kode.extend_from_slice(&[0xab]);
            }
            lain => {
                return Err(self.galat(nomor, format!("rep '{}' belum didukung", lain)));
            }
        }
        self.tulis_byte(0xf3);
        if let Some(byte) = rex.byte() {
            self.tulis_byte(byte);
        }
        self.lampirkan(&kode);
        Ok(())
    }

    fn galat(&self, nomor: usize, pesan: impl Into<String>) -> Galat {
        Galat::kompilasi(format!("perakit natif baris {}: {}", nomor, pesan.into()))
    }

    fn bentuk_berkas(&mut self) -> Result<Vec<u8>, Galat> {
        let teks_off = sejajarkan_ke(64 + 56, 16);
        let teks_va = SVARA_VADDR + teks_off as u64;
        let rodata_off = sejajarkan_ke(teks_off + self.teks.len(), 16);
        let rodata_va = SVARA_VADDR + rodata_off as u64;
        let isi_berkas = sejajarkan_ke(rodata_off + self.rodata.len(), 16);
        let bss_va = SVARA_VADDR + isi_berkas as u64;
        let ukuran_memori = isi_berkas + self.ukuran_bss;

        let alamat = |bagian: Bagian, offset: usize| -> Option<u64> {
            match bagian {
                Bagian::Teks => Some(teks_va + offset as u64),
                Bagian::Rodata => Some(rodata_va + offset as u64),
                Bagian::Bss => Some(bss_va + offset as u64),
                Bagian::Abaikan => None,
            }
        };

        let (bagian_masuk, offset_masuk) = self
            .label
            .get("_start")
            .cloned()
            .ok_or_else(|| Galat::kompilasi("perakit natif: label '_start' tidak ditemukan"))?;
        let entri = alamat(bagian_masuk, offset_masuk).ok_or_else(|| {
            Galat::kompilasi("perakit natif: '_start' tidak berada di bagian kode")
        })?;

        let mut tempelan = Vec::new();
        for relok in &self.relokasi {
            let (bagian_target, offset_target) =
                self.label.get(&relok.simbol).cloned().ok_or_else(|| {
                    Galat::kompilasi(format!(
                        "perakit natif: label '{}' tidak ditemukan",
                        relok.simbol
                    ))
                })?;
            let tujuan = alamat(bagian_target, offset_target).ok_or_else(|| {
                Galat::kompilasi(format!(
                    "perakit natif: label '{}' tidak menunjuk lokasi yang dapat dialamatkan",
                    relok.simbol
                ))
            })?;
            let dasar_bagian = match relok.bagian {
                Bagian::Teks => teks_va,
                Bagian::Rodata => rodata_va,
                lain => {
                    return Err(Galat::kompilasi(format!(
                        "perakit natif: relokasi pada bagian {:?} tidak didukung",
                        lain
                    )));
                }
            };
            let sumber = dasar_bagian + relok.posisi as u64;
            let selisih = match relok.jenis {
                JenisRelokasi::Rel32 | JenisRelokasi::Rip32 => tujuan as i64 - (sumber as i64 + 4),
            };
            let selisih = i32::try_from(selisih).map_err(|_| {
                Galat::kompilasi(format!(
                    "perakit natif: jarak relokasi '{}' terlalu jauh",
                    relok.simbol
                ))
            })?;
            tempelan.push((relok.bagian, relok.posisi, selisih));
        }

        for (bagian, posisi, nilai) in tempelan {
            let buffer = match bagian {
                Bagian::Teks => &mut self.teks,
                Bagian::Rodata => &mut self.rodata,
                _ => continue,
            };
            let akhir = posisi + 4;
            if akhir > buffer.len() {
                return Err(Galat::kompilasi(
                    "perakit natif: relokasi di luar batas bagian",
                ));
            }
            buffer[posisi..akhir].copy_from_slice(&nilai.to_le_bytes());
        }

        let mut berkas = vec![0u8; teks_off];
        tulis_kepala_elf(&mut berkas, entri, isi_berkas as u64, ukuran_memori as u64);
        berkas.extend_from_slice(&self.teks);
        berkas.resize(rodata_off, 0);
        berkas.extend_from_slice(&self.rodata);
        berkas.resize(isi_berkas, 0);
        Ok(berkas)
    }
}

fn sejajarkan_ke(nilai: usize, batas: usize) -> usize {
    if batas <= 1 {
        nilai
    } else {
        nilai.div_ceil(batas) * batas
    }
}

fn tulis_kepala_elf(berkas: &mut [u8], entri: u64, ukuran_berkas: u64, ukuran_memori: u64) {
    // e_ident
    berkas[0..4].copy_from_slice(b"\x7fELF");
    berkas[4] = 2; // ELFCLASS64
    berkas[5] = 1; // ELFDATA2LSB
    berkas[6] = 1; // EV_CURRENT
    berkas[7] = 0; // ELFOSABI_NONE
    // e_type, e_machine, e_version
    berkas[16..18].copy_from_slice(&2u16.to_le_bytes()); // ET_EXEC
    berkas[18..20].copy_from_slice(&62u16.to_le_bytes()); // EM_X86_64
    berkas[20..24].copy_from_slice(&1u32.to_le_bytes());
    berkas[24..32].copy_from_slice(&entri.to_le_bytes());
    berkas[32..40].copy_from_slice(&64u64.to_le_bytes()); // e_phoff
    berkas[40..48].copy_from_slice(&0u64.to_le_bytes()); // e_shoff
    berkas[48..52].copy_from_slice(&0u32.to_le_bytes()); // e_flags
    berkas[52..54].copy_from_slice(&64u16.to_le_bytes()); // e_ehsize
    berkas[54..56].copy_from_slice(&56u16.to_le_bytes()); // e_phentsize
    berkas[56..58].copy_from_slice(&1u16.to_le_bytes()); // e_phnum
    berkas[58..60].copy_from_slice(&0u16.to_le_bytes()); // e_shentsize
    berkas[60..62].copy_from_slice(&0u16.to_le_bytes()); // e_shnum
    berkas[62..64].copy_from_slice(&0u16.to_le_bytes()); // e_shstrndx

    let ph = 64;
    berkas[ph..ph + 4].copy_from_slice(&1u32.to_le_bytes()); // PT_LOAD
    berkas[ph + 4..ph + 8].copy_from_slice(&7u32.to_le_bytes()); // RWX
    berkas[ph + 8..ph + 16].copy_from_slice(&0u64.to_le_bytes()); // p_offset
    berkas[ph + 16..ph + 24].copy_from_slice(&SVARA_VADDR.to_le_bytes()); // p_vaddr
    berkas[ph + 24..ph + 32].copy_from_slice(&SVARA_VADDR.to_le_bytes()); // p_paddr
    berkas[ph + 32..ph + 40].copy_from_slice(&ukuran_berkas.to_le_bytes()); // p_filesz
    berkas[ph + 40..ph + 48].copy_from_slice(&ukuran_memori.to_le_bytes()); // p_memsz
    berkas[ph + 48..ph + 56].copy_from_slice(&HALAMAN.to_le_bytes()); // p_align
}

fn parse_angka(teks: &str) -> Option<i64> {
    let teks = teks.trim();
    let (negatif, inti) = match teks.strip_prefix('-') {
        Some(sisa) => (true, sisa),
        None => (false, teks.strip_prefix('+').unwrap_or(teks)),
    };
    let nilai = if let Some(hex) = inti.strip_prefix("0x").or_else(|| inti.strip_prefix("0X")) {
        i64::from_str_radix(hex, 16).ok()?
    } else {
        inti.parse::<i64>().ok()?
    };
    Some(if negatif { -nilai } else { nilai })
}

fn urai_operand(sisa: &str) -> Result<Vec<Operand>, String> {
    let mut hasil = Vec::new();
    let sisa = sisa.trim();
    if sisa.is_empty() {
        return Ok(hasil);
    }
    for bagian in pisah_koma(sisa) {
        hasil.push(urai_satu(bagian.trim())?);
    }
    Ok(hasil)
}

fn pisah_koma(teks: &str) -> Vec<&str> {
    let mut hasil = Vec::new();
    let mut kedalaman = 0i32;
    let mut mulai = 0usize;
    for (indeks, karakter) in teks.char_indices() {
        match karakter {
            '(' => kedalaman += 1,
            ')' => kedalaman -= 1,
            ',' if kedalaman == 0 => {
                hasil.push(&teks[mulai..indeks]);
                mulai = indeks + 1;
            }
            _ => {}
        }
    }
    hasil.push(&teks[mulai..]);
    hasil
}

fn urai_satu(teks: &str) -> Result<Operand, String> {
    if let Some(sisa) = teks.strip_prefix('$') {
        let nilai = parse_angka(sisa).ok_or_else(|| format!("immediate '{}' tidak valid", teks))?;
        return Ok(Operand::Segera(nilai));
    }
    if let Some(reg) = teks.strip_prefix('%') {
        return urai_reg(reg)
            .map(Operand::Reg)
            .ok_or_else(|| format!("register '{}' tidak dikenal", teks));
    }
    if let Some(kurung) = teks.find('(') {
        let tutup = teks
            .rfind(')')
            .ok_or_else(|| format!("operand memori '{}' tidak lengkap", teks))?;
        let awalan = teks[..kurung].trim();
        let dalam = &teks[kurung + 1..tutup];
        let mut mem = Mem {
            skala: 1,
            ..Mem::default()
        };
        let komponen: Vec<&str> = dalam.split(',').map(|s| s.trim()).collect();
        let dasar = komponen.first().copied().unwrap_or("");
        if !dasar.is_empty() {
            let nama = dasar.strip_prefix('%').unwrap_or(dasar);
            let reg = urai_reg(nama)
                .ok_or_else(|| format!("register dasar '{}' tidak dikenal", dasar))?;
            if nama == "rip" {
                mem.rip = true;
            } else {
                mem.dasar = Some(reg);
            }
        }
        if let Some(indeks) = komponen.get(1).filter(|s| !s.is_empty()) {
            let nama = indeks.strip_prefix('%').unwrap_or(indeks);
            mem.indeks = Some(
                urai_reg(nama)
                    .ok_or_else(|| format!("register indeks '{}' tidak dikenal", indeks))?,
            );
        }
        if let Some(skala) = komponen.get(2).filter(|s| !s.is_empty()) {
            mem.skala = parse_angka(skala)
                .filter(|n| matches!(n, 1 | 2 | 4 | 8))
                .ok_or_else(|| format!("skala '{}' tidak valid", skala))?
                as u8;
        }
        if mem.rip {
            if !awalan.is_empty() {
                let (simbol, tambahan) = pisah_simbol(awalan);
                mem.simbol = Some(simbol);
                mem.disp = tambahan;
            }
        } else if !awalan.is_empty() {
            mem.disp = parse_angka(awalan)
                .ok_or_else(|| format!("displacement '{}' tidak valid", awalan))?;
        }
        return Ok(Operand::Mem(mem));
    }
    Ok(Operand::Simbol(teks.to_string()))
}

fn pisah_simbol(teks: &str) -> (String, i64) {
    if let Some(posisi) = teks.rfind(['+', '-'])
        && posisi > 0
        && let Some(nilai) = parse_angka(&teks[posisi..])
    {
        return (teks[..posisi].to_string(), nilai);
    }
    (teks.to_string(), 0)
}

fn urai_reg(nama: &str) -> Option<Reg> {
    let (kode, ukuran) = match nama {
        "rax" => (0, 8),
        "rcx" => (1, 8),
        "rdx" => (2, 8),
        "rbx" => (3, 8),
        "rsp" => (4, 8),
        "rbp" => (5, 8),
        "rsi" => (6, 8),
        "rdi" => (7, 8),
        "r8" => (8, 8),
        "r9" => (9, 8),
        "r10" => (10, 8),
        "r11" => (11, 8),
        "r12" => (12, 8),
        "r13" => (13, 8),
        "r14" => (14, 8),
        "r15" => (15, 8),
        "eax" => (0, 4),
        "ecx" => (1, 4),
        "edx" => (2, 4),
        "ebx" => (3, 4),
        "esp" => (4, 4),
        "ebp" => (5, 4),
        "esi" => (6, 4),
        "edi" => (7, 4),
        "r8d" => (8, 4),
        "r9d" => (9, 4),
        "r10d" => (10, 4),
        "r11d" => (11, 4),
        "r12d" => (12, 4),
        "r13d" => (13, 4),
        "r14d" => (14, 4),
        "r15d" => (15, 4),
        "al" => (0, 1),
        "cl" => (1, 1),
        "dl" => (2, 1),
        "bl" => (3, 1),
        "spl" => (4, 1),
        "bpl" => (5, 1),
        "sil" => (6, 1),
        "dil" => (7, 1),
        "r8b" => (8, 1),
        "r9b" => (9, 1),
        "r10b" => (10, 1),
        "r11b" => (11, 1),
        "r12b" => (12, 1),
        "r13b" => (13, 1),
        "r14b" => (14, 1),
        "r15b" => (15, 1),
        "rip" => (0xff, 8),
        _ => return None,
    };
    Some(Reg { kode, ukuran })
}

fn reg_kode(reg: &Reg) -> u8 {
    reg.kode & 0x07
}

fn butuh_rex_8bit(reg: &Reg) -> bool {
    reg.ukuran == 1 && reg.kode >= 4
}

fn atur_rex_rm(rex: &mut Rex, operand: &Operand) {
    match operand {
        Operand::Reg(reg) => {
            if reg.kode >= 8 {
                rex.b = true;
            }
            if butuh_rex_8bit(reg) {
                rex.paksa = true;
            }
        }
        Operand::Mem(mem) => {
            if let Some(dasar) = &mem.dasar
                && dasar.kode >= 8
            {
                rex.b = true;
            }
            if let Some(indeks) = &mem.indeks
                && indeks.kode >= 8
            {
                rex.x = true;
            }
            if let Some(dasar) = &mem.dasar
                && butuh_rex_8bit(dasar)
            {
                rex.paksa = true;
            }
        }
        _ => {}
    }
}

/// Tulis ModRM (dan SIB/displacement bila perlu) ke `keluaran`.
fn tulis_rm(
    rex: &mut Rex,
    rm: &Operand,
    field_reg: u8,
    keluaran: &mut Vec<u8>,
    relokasi_sementara: &mut Vec<(usize, String, JenisRelokasi)>,
) {
    if field_reg >= 8 {
        rex.r = true;
    }
    match rm {
        Operand::Reg(reg) => {
            if reg.kode >= 8 {
                rex.b = true;
            }
            if butuh_rex_8bit(reg) {
                rex.paksa = true;
            }
            keluaran.push(0xc0 | ((field_reg & 0x07) << 3) | reg_kode(reg));
        }
        Operand::Mem(mem) => {
            atur_rex_rm(rex, rm);
            if mem.rip {
                keluaran.push(((field_reg & 0x07) << 3) | 0x05);
                let posisi = keluaran.len();
                keluaran.extend_from_slice(&[0, 0, 0, 0]);
                if let Some(simbol) = &mem.simbol {
                    relokasi_sementara.push((posisi, simbol.clone(), JenisRelokasi::Rip32));
                }
                return;
            }

            let dasar = mem.dasar.as_ref().map(|r| r.kode & 0x07);
            let indeks = mem.indeks.as_ref().map(|r| r.kode & 0x07);
            let butuh_sib = indeks.is_some() || dasar == Some(4) || dasar.is_none();

            let (mod_bits, disp_bytes) = match dasar {
                None => (0x00, Some(mem.disp)),
                Some(dasar_kode) => {
                    if mem.disp == 0 && dasar_kode != 5 {
                        (0x00, None)
                    } else if (-128..=127).contains(&mem.disp) {
                        (0x01, Some(mem.disp))
                    } else {
                        (0x02, Some(mem.disp))
                    }
                }
            };

            let rm_bits = if butuh_sib { 0x04 } else { dasar.unwrap() };
            keluaran.push((mod_bits << 6) | ((field_reg & 0x07) << 3) | rm_bits);

            if butuh_sib {
                let indeks_bits = indeks.unwrap_or(0x04);
                let dasar_bits = dasar.unwrap_or(0x05);
                let skala_bits = match mem.skala {
                    1 => 0,
                    2 => 1,
                    4 => 2,
                    8 => 3,
                    _ => 0,
                };
                keluaran.push((skala_bits << 6) | (indeks_bits << 3) | dasar_bits);
            }

            match (mod_bits, disp_bytes) {
                (0x01, Some(disp)) => keluaran.push(disp as i8 as u8),
                (0x02, Some(disp)) | (0x00, Some(disp)) => {
                    keluaran.extend_from_slice(&(disp as i32).to_le_bytes());
                }
                _ => {}
            }
        }
        _ => {}
    }
}

fn ukuran_operand(operand: &Operand) -> Option<u8> {
    match operand {
        Operand::Reg(reg) => Some(reg.ukuran),
        _ => None,
    }
}

fn ukuran_utama(operand: &[Operand], bawaan: u8) -> u8 {
    operand.iter().find_map(ukuran_operand).unwrap_or(bawaan)
}

fn reg_dari(operand: &Operand) -> Option<&Reg> {
    match operand {
        Operand::Reg(reg) => Some(reg),
        _ => None,
    }
}

impl Perakit {
    #[allow(clippy::too_many_arguments)]
    fn encode(
        &mut self,
        mnemonic: &str,
        operand: &[Operand],
        kode: &mut Vec<u8>,
        rex: &mut Rex,
        nomor: usize,
    ) -> Result<Vec<(usize, String, JenisRelokasi)>, Galat> {
        let mut relokasi_sementara: Vec<(usize, String, JenisRelokasi)> = Vec::new();
        self.encode_dalam(mnemonic, operand, kode, rex, &mut relokasi_sementara, nomor)?;
        Ok(relokasi_sementara)
    }

    #[allow(clippy::too_many_arguments)]
    fn encode_dalam(
        &mut self,
        mnemonic: &str,
        operand: &[Operand],
        kode: &mut Vec<u8>,
        rex: &mut Rex,
        rel: &mut Vec<(usize, String, JenisRelokasi)>,
        nomor: usize,
    ) -> Result<(), Galat> {
        let aritas = |n: usize| -> Result<(), Galat> {
            if operand.len() == n {
                Ok(())
            } else {
                Err(self.galat(
                    nomor,
                    format!(
                        "'{}' membutuhkan {} operand, diberikan {}",
                        mnemonic,
                        n,
                        operand.len()
                    ),
                ))
            }
        };

        match mnemonic {
            "mov" | "movb" => {
                let ukuran_paksa = if mnemonic == "movb" { Some(1) } else { None };
                self.encode_mov(operand, kode, rex, rel, ukuran_paksa, nomor)
            }
            "movabs" => {
                aritas(2)?;
                let reg = reg_dari(&operand[1])
                    .ok_or_else(|| self.galat(nomor, "tujuan movabs harus register"))?;
                let Operand::Segera(nilai) = &operand[0] else {
                    return Err(self.galat(nomor, "sumber movabs harus immediate"));
                };
                rex.w = true;
                if reg.kode >= 8 {
                    rex.b = true;
                }
                kode.push(0xb8 + reg_kode(reg));
                kode.extend_from_slice(&nilai.to_le_bytes());
                Ok(())
            }
            "movzbl" | "movzbq" => {
                aritas(2)?;
                let (sumber, tujuan) = (&operand[0], &operand[1]);
                let reg = reg_dari(tujuan)
                    .ok_or_else(|| self.galat(nomor, "tujuan movzx harus register"))?;
                if mnemonic == "movzbq" {
                    rex.w = true;
                }
                if reg.kode >= 8 {
                    rex.r = true;
                }
                kode.extend_from_slice(&[0x0f, 0xb6]);
                tulis_rm(rex, sumber, reg.kode, kode, rel);
                Ok(())
            }
            "lea" => {
                aritas(2)?;
                let reg = reg_dari(&operand[1])
                    .ok_or_else(|| self.galat(nomor, "tujuan lea harus register"))?;
                rex.w = true;
                if reg.kode >= 8 {
                    rex.r = true;
                }
                kode.push(0x8d);
                tulis_rm(rex, &operand[0], reg.kode, kode, rel);
                Ok(())
            }
            "add" | "sub" | "and" | "or" | "xor" | "cmp" | "cmpb" => {
                let ukuran_paksa = if mnemonic == "cmpb" { Some(1) } else { None };
                self.encode_aritmetika(mnemonic, operand, kode, rex, rel, ukuran_paksa, nomor)
            }
            "test" => self.encode_test(operand, kode, rex, rel, nomor),
            "imul" => self.encode_imul(operand, kode, rex, rel, nomor),
            "idiv" | "div" => {
                aritas(1)?;
                let ukuran = ukuran_utama(operand, 8);
                if ukuran == 8 {
                    rex.w = true;
                }
                let ext = if mnemonic == "idiv" { 7 } else { 6 };
                kode.push(0xf7);
                tulis_rm(rex, &operand[0], ext, kode, rel);
                Ok(())
            }
            "neg" | "not" => {
                aritas(1)?;
                if ukuran_utama(operand, 8) == 8 {
                    rex.w = true;
                }
                let ext = if mnemonic == "neg" { 3 } else { 2 };
                kode.push(0xf7);
                tulis_rm(rex, &operand[0], ext, kode, rel);
                Ok(())
            }
            "inc" | "dec" => {
                aritas(1)?;
                if ukuran_utama(operand, 8) == 8 {
                    rex.w = true;
                }
                let ext = if mnemonic == "inc" { 0 } else { 1 };
                kode.push(0xff);
                tulis_rm(rex, &operand[0], ext, kode, rel);
                Ok(())
            }
            "shl" | "shr" => {
                aritas(2)?;
                if ukuran_utama(&operand[1..], 8) == 8 {
                    rex.w = true;
                }
                let ext = if mnemonic == "shl" { 4 } else { 5 };
                let sumber = &operand[0];
                if let Operand::Reg(reg) = sumber {
                    if reg.ukuran == 1 && reg.kode == 1 {
                        kode.push(0xd3);
                    } else {
                        return Err(
                            self.galat(nomor, "hanya '%cl' register yang didukung untuk shift")
                        );
                    }
                } else {
                    let nilai = match sumber {
                        Operand::Segera(v) => *v as u8,
                        _ => return Err(self.galat(nomor, "jumlah shift tidak valid")),
                    };
                    kode.push(0xc1);
                    let _ = nilai;
                }
                tulis_rm(rex, &operand[1], ext, kode, rel);
                if let Operand::Segera(v) = sumber {
                    kode.push(*v as u8);
                }
                Ok(())
            }
            "setl" | "setle" | "sete" | "setne" | "setg" | "setge" | "seta" | "setae" | "setb"
            | "setbe" | "sets" | "setns" => {
                aritas(1)?;
                let opcode = match mnemonic {
                    "sete" => 0x94,
                    "setne" => 0x95,
                    "setl" => 0x9c,
                    "setle" => 0x9e,
                    "setg" => 0x9f,
                    "setge" => 0x9d,
                    "seta" => 0x97,
                    "setae" => 0x93,
                    "setb" => 0x92,
                    "setbe" => 0x96,
                    "sets" => 0x98,
                    "setns" => 0x99,
                    _ => unreachable!(),
                };
                kode.extend_from_slice(&[0x0f, opcode]);
                tulis_rm(rex, &operand[0], 0, kode, rel);
                Ok(())
            }
            "push" | "pop" => {
                aritas(1)?;
                let reg = reg_dari(&operand[0]).ok_or_else(|| {
                    self.galat(nomor, format!("'{}' hanya menerima register", mnemonic))
                })?;
                if reg.kode >= 8 {
                    rex.b = true;
                }
                let dasar = if mnemonic == "push" { 0x50 } else { 0x58 };
                kode.push(dasar + reg_kode(reg));
                Ok(())
            }
            "call" => {
                aritas(1)?;
                let simbol = simbol_dari(&operand[0], self, nomor)?;
                kode.push(0xe8);
                rel.push((kode.len(), simbol, JenisRelokasi::Rel32));
                kode.extend_from_slice(&[0, 0, 0, 0]);
                Ok(())
            }
            "jmp" => {
                aritas(1)?;
                let simbol = simbol_dari(&operand[0], self, nomor)?;
                kode.push(0xe9);
                rel.push((kode.len(), simbol, JenisRelokasi::Rel32));
                kode.extend_from_slice(&[0, 0, 0, 0]);
                Ok(())
            }
            "je" | "jz" | "jne" | "jnz" | "ja" | "jae" | "jb" | "jbe" | "jg" | "jge" | "jl"
            | "jle" | "js" | "jns" => {
                aritas(1)?;
                let opcode = match mnemonic {
                    "je" | "jz" => 0x84,
                    "jne" | "jnz" => 0x85,
                    "ja" => 0x87,
                    "jae" => 0x83,
                    "jb" => 0x82,
                    "jbe" => 0x86,
                    "jg" => 0x8f,
                    "jge" => 0x8d,
                    "jl" => 0x8c,
                    "jle" => 0x8e,
                    "js" => 0x88,
                    "jns" => 0x89,
                    _ => unreachable!(),
                };
                let simbol = simbol_dari(&operand[0], self, nomor)?;
                kode.extend_from_slice(&[0x0f, opcode]);
                rel.push((kode.len(), simbol, JenisRelokasi::Rel32));
                kode.extend_from_slice(&[0, 0, 0, 0]);
                Ok(())
            }
            "ret" => {
                aritas(0)?;
                kode.push(0xc3);
                Ok(())
            }
            "leave" => {
                aritas(0)?;
                kode.push(0xc9);
                Ok(())
            }
            "syscall" => {
                aritas(0)?;
                kode.extend_from_slice(&[0x0f, 0x05]);
                Ok(())
            }
            "cqto" | "cltd" | "cdq" | "cwtl" => {
                aritas(0)?;
                match mnemonic {
                    "cqto" => {
                        rex.w = true;
                        kode.push(0x99);
                    }
                    "cltd" | "cdq" => kode.push(0x99),
                    _ => kode.push(0x98),
                }
                Ok(())
            }
            "nop" => {
                aritas(0)?;
                kode.push(0x90);
                Ok(())
            }
            lain => Err(self.galat(nomor, format!("instruksi '{}' belum didukung", lain))),
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn encode_mov(
        &mut self,
        operand: &[Operand],
        kode: &mut Vec<u8>,
        rex: &mut Rex,
        rel: &mut Vec<(usize, String, JenisRelokasi)>,
        ukuran_paksa: Option<u8>,
        nomor: usize,
    ) -> Result<(), Galat> {
        if operand.len() != 2 {
            return Err(self.galat(nomor, "'mov' membutuhkan 2 operand"));
        }
        let (sumber, tujuan) = (&operand[0], &operand[1]);
        let ukuran = ukuran_paksa
            .or_else(|| ukuran_operand(sumber))
            .or_else(|| ukuran_operand(tujuan))
            .unwrap_or(8);

        match (sumber, tujuan) {
            (Operand::Segera(nilai), Operand::Reg(reg)) => {
                let reg = reg.clone();
                match reg.ukuran {
                    1 => {
                        if reg.kode >= 8 {
                            rex.b = true;
                        }
                        if butuh_rex_8bit(&reg) {
                            rex.paksa = true;
                        }
                        kode.push(0xb0 + reg_kode(&reg));
                        kode.push(*nilai as u8);
                    }
                    4 => {
                        if reg.kode >= 8 {
                            rex.b = true;
                        }
                        kode.push(0xb8 + reg_kode(&reg));
                        kode.extend_from_slice(&(*nilai as i32).to_le_bytes());
                    }
                    _ => {
                        rex.w = true;
                        if reg.kode >= 8 {
                            rex.b = true;
                        }
                        kode.push(0xb8 + reg_kode(&reg));
                        kode.extend_from_slice(&nilai.to_le_bytes());
                    }
                }
                Ok(())
            }
            (Operand::Segera(nilai), Operand::Mem(_)) => {
                if ukuran == 1 {
                    kode.push(0xc6);
                    tulis_rm(rex, tujuan, 0, kode, rel);
                    kode.push(*nilai as u8);
                } else {
                    if ukuran == 8 {
                        rex.w = true;
                    }
                    kode.push(0xc7);
                    tulis_rm(rex, tujuan, 0, kode, rel);
                    kode.extend_from_slice(&(*nilai as i32).to_le_bytes());
                }
                Ok(())
            }
            (Operand::Reg(reg), _) => {
                let reg = reg.clone();
                if reg.ukuran == 1 && butuh_rex_8bit(&reg) {
                    rex.paksa = true;
                }
                if reg.ukuran == 8 {
                    rex.w = true;
                } else if reg.ukuran == 2 {
                    kode.push(0x66);
                }
                kode.push(if reg.ukuran == 1 { 0x88 } else { 0x89 });
                tulis_rm(rex, tujuan, reg.kode, kode, rel);
                Ok(())
            }
            (_, Operand::Reg(reg)) => {
                let reg = reg.clone();
                if reg.ukuran == 8 {
                    rex.w = true;
                } else if reg.ukuran == 2 {
                    kode.push(0x66);
                }
                kode.push(if reg.ukuran == 1 { 0x8a } else { 0x8b });
                tulis_rm(rex, sumber, reg.kode, kode, rel);
                Ok(())
            }
            (Operand::Mem(_), Operand::Mem(_)) => {
                Err(self.galat(nomor, "mov tidak bisa memindahkan memori ke memori"))
            }
            _ => Err(self.galat(nomor, "operand mov tidak valid")),
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn encode_aritmetika(
        &mut self,
        mnemonic: &str,
        operand: &[Operand],
        kode: &mut Vec<u8>,
        rex: &mut Rex,
        rel: &mut Vec<(usize, String, JenisRelokasi)>,
        ukuran_paksa: Option<u8>,
        nomor: usize,
    ) -> Result<(), Galat> {
        if operand.len() != 2 {
            return Err(self.galat(nomor, format!("'{}' membutuhkan 2 operand", mnemonic)));
        }
        let ext = match mnemonic {
            "add" => 0,
            "or" => 1,
            "and" => 4,
            "sub" => 5,
            "xor" => 6,
            "cmp" | "cmpb" => 7,
            _ => unreachable!(),
        };
        let opcode_reg = match mnemonic {
            "add" => 0x01,
            "sub" => 0x29,
            "and" => 0x21,
            "or" => 0x09,
            "xor" => 0x31,
            "cmp" | "cmpb" => 0x39,
            _ => unreachable!(),
        };
        let opcode_mem = match (mnemonic, ukuran_paksa) {
            ("add", Some(1)) => 0x02,
            ("or", Some(1)) => 0x0a,
            ("and", Some(1)) => 0x22,
            ("sub", Some(1)) => 0x2a,
            ("xor", Some(1)) => 0x32,
            ("cmp" | "cmpb", Some(1)) => 0x3a,
            ("add", _) => 0x03,
            ("or", _) => 0x0b,
            ("and", _) => 0x23,
            ("sub", _) => 0x2b,
            ("xor", _) => 0x33,
            ("cmp" | "cmpb", _) => 0x3b,
            _ => unreachable!(),
        };
        let (sumber, tujuan) = (&operand[0], &operand[1]);
        let ukuran = ukuran_paksa
            .or_else(|| ukuran_operand(sumber))
            .or_else(|| ukuran_operand(tujuan))
            .unwrap_or(8);

        if let Operand::Segera(nilai) = sumber {
            if ukuran == 8 {
                rex.w = true;
            } else if ukuran == 2 {
                kode.push(0x66);
            }
            kode.push(if ukuran == 1 { 0x80 } else { 0x81 });
            tulis_rm(rex, tujuan, ext, kode, rel);
            if ukuran == 1 {
                kode.push(*nilai as u8);
            } else {
                kode.extend_from_slice(&(*nilai as i32).to_le_bytes());
            }
            return Ok(());
        }

        if ukuran == 8 {
            rex.w = true;
        } else if ukuran == 2 {
            kode.push(0x66);
        }

        match (sumber, tujuan) {
            (Operand::Reg(reg), _) => {
                let reg = reg.clone();
                if butuh_rex_8bit(&reg) {
                    rex.paksa = true;
                }
                kode.push(if ukuran == 1 {
                    opcode_reg - 1
                } else {
                    opcode_reg
                });
                tulis_rm(rex, tujuan, reg.kode, kode, rel);
            }
            (Operand::Mem(_), Operand::Reg(_)) => {
                let tujuan_reg = reg_dari(tujuan).unwrap().clone();
                kode.push(opcode_mem);
                tulis_rm(rex, sumber, tujuan_reg.kode, kode, rel);
            }
            _ => return Err(self.galat(nomor, "operand aritmetika tidak valid")),
        }
        Ok(())
    }

    fn encode_test(
        &mut self,
        operand: &[Operand],
        kode: &mut Vec<u8>,
        rex: &mut Rex,
        rel: &mut Vec<(usize, String, JenisRelokasi)>,
        nomor: usize,
    ) -> Result<(), Galat> {
        if operand.len() != 2 {
            return Err(self.galat(nomor, "'test' membutuhkan 2 operand"));
        }
        let ukuran = ukuran_utama(operand, 8);
        if let Operand::Segera(nilai) = &operand[0] {
            if ukuran == 8 {
                rex.w = true;
            }
            kode.push(if ukuran == 1 { 0xf6 } else { 0xf7 });
            tulis_rm(rex, &operand[1], 0, kode, rel);
            if ukuran == 1 {
                kode.push(*nilai as u8);
            } else {
                kode.extend_from_slice(&(*nilai as i32).to_le_bytes());
            }
            return Ok(());
        }
        if ukuran == 8 {
            rex.w = true;
        }
        let reg = reg_dari(&operand[0])
            .or_else(|| reg_dari(&operand[1]))
            .ok_or_else(|| self.galat(nomor, "test membutuhkan register"))?;
        let reg = reg.clone();
        kode.push(if ukuran == 1 { 0x84 } else { 0x85 });
        // AT&T: test src, dst. Gunakan register sumber sebagai field reg.
        let (rm, field) = if reg_dari(&operand[0]).is_some() {
            (&operand[1], reg.kode)
        } else {
            (&operand[0], reg.kode)
        };
        tulis_rm(rex, rm, field, kode, rel);
        Ok(())
    }

    fn encode_imul(
        &mut self,
        operand: &[Operand],
        kode: &mut Vec<u8>,
        rex: &mut Rex,
        rel: &mut Vec<(usize, String, JenisRelokasi)>,
        nomor: usize,
    ) -> Result<(), Galat> {
        if operand.len() != 2 {
            return Err(self.galat(nomor, "'imul' membutuhkan 2 operand"));
        }
        let (sumber, tujuan) = (&operand[0], &operand[1]);
        let reg = reg_dari(tujuan)
            .ok_or_else(|| self.galat(nomor, "tujuan imul harus register"))?
            .clone();
        if reg.ukuran == 8 {
            rex.w = true;
        }
        if let Operand::Segera(nilai) = sumber {
            kode.push(0x69);
            tulis_rm(rex, tujuan, reg.kode, kode, rel);
            kode.extend_from_slice(&(*nilai as i32).to_le_bytes());
        } else {
            kode.extend_from_slice(&[0x0f, 0xaf]);
            tulis_rm(rex, sumber, reg.kode, kode, rel);
        }
        Ok(())
    }
}

fn simbol_dari(operand: &Operand, perakit: &Perakit, nomor: usize) -> Result<String, Galat> {
    match operand {
        Operand::Simbol(nama) => Ok(nama.clone()),
        Operand::Mem(mem) if mem.rip => mem
            .simbol
            .clone()
            .ok_or_else(|| perakit.galat(nomor, "operand simbol tidak lengkap")),
        _ => Err(perakit.galat(nomor, "operand harus berupa label")),
    }
}
