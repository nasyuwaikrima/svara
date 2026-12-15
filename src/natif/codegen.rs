//! Generator kode x86-64 untuk Svara Core (backend natif F2).
//!
//! Semua nilai yang didukung berada di `%rax` selebar 64 bit. Nilai agregat
//! (teks, daftar, struct, array) direpresentasikan sebagai pointer ke arena.
//! Nilai sementara disimpan di stack, sehingga pemanggilan fungsi tidak merusak
//! operand yang belum dipakai. Setiap fungsi memakai ABI System V AMD64 dan
//! frame yang selalu selaras 16 byte.

use super::inferensi::TandaTangan;
use super::tipe::{PetaStruktur, Tipe, resolusi, tata_letak, ukuran_struktur};
use crate::bahasa::ast::{Ekspresi, OperatorBiner, Parameter, Pernyataan};
use crate::diagnostik::Galat;
use std::collections::{HashMap, HashSet};
use std::fmt::Write as _;

struct Slot {
    indeks: usize,
    tipe: Tipe,
}

/// Keadaan satu fungsi: slot lokal, lingkup leksikal, dan konteks perulangan.
struct Konteks {
    slot: HashMap<String, Slot>,
    slot_berikut: usize,
    lingkup: Vec<HashSet<String>>,
    perulangan: Vec<(String, String)>,
    label_kembali: String,
    tipe_kembali: Tipe,
    tumpukan: usize,
    level_atas: bool,
}

impl Konteks {
    fn baru(
        label_kembali: String,
        parameter: &[Parameter],
        tipe_parameter: &[Tipe],
        tipe_kembali: Tipe,
    ) -> Self {
        let mut konteks = Self {
            slot: HashMap::new(),
            slot_berikut: 0,
            lingkup: vec![HashSet::new()],
            perulangan: Vec::new(),
            label_kembali,
            tipe_kembali,
            tumpukan: 0,
            level_atas: false,
        };

        for (parameter, tipe) in parameter.iter().zip(tipe_parameter.iter()) {
            let indeks = konteks.ambil_slot();
            konteks.slot.insert(
                parameter.nama.clone(),
                Slot {
                    indeks,
                    tipe: tipe.clone(),
                },
            );
            konteks
                .lingkup
                .last_mut()
                .expect("lingkup akar selalu ada")
                .insert(parameter.nama.clone());
        }

        konteks
    }

    fn ambil_slot(&mut self) -> usize {
        let indeks = self.slot_berikut;
        self.slot_berikut += 1;
        indeks
    }

    fn deklarasikan(&mut self, nama: &str, tipe: Tipe) -> Result<(), Galat> {
        if self.slot.contains_key(nama) {
            return Err(galat(format!(
                "variabel '{}' dideklarasikan lebih dari sekali; backend natif belum mendukung shadowing",
                nama
            )));
        }

        let indeks = self.ambil_slot();
        self.slot.insert(nama.to_string(), Slot { indeks, tipe });
        self.lingkup
            .last_mut()
            .expect("lingkup aktif selalu ada")
            .insert(nama.to_string());
        Ok(())
    }

    /// Tutup lingkup teratas dan buang nama-namanya agar bisa dipakai ulang
    /// di blok bersaudara.
    fn tutup_lingkup(&mut self) {
        if let Some(lingkup) = self.lingkup.pop() {
            for nama in lingkup {
                self.slot.remove(&nama);
            }
        }
    }

    fn cari_slot(&self, nama: &str) -> Option<&Slot> {
        let terlihat = self
            .lingkup
            .iter()
            .rev()
            .any(|lingkup| lingkup.contains(nama));
        if terlihat { self.slot.get(nama) } else { None }
    }

    fn cari_tipe(&self, nama: &str) -> Option<Tipe> {
        self.cari_slot(nama).map(|slot| slot.tipe.clone())
    }
}

fn galat(pesan: impl Into<String>) -> Galat {
    Galat::kompilasi(pesan)
}

/// Apakah nilai bertipe `aktual` boleh dipakai di tempat bertipe `harapan`.
fn cocok(aktual: &Tipe, harapan: &Tipe) -> bool {
    aktual.kompatibel_dengan(harapan)
}

fn nama_struktur_dari(tipe: &Tipe) -> Result<String, Galat> {
    match tipe {
        Tipe::Struktur(nama) => Ok(nama.clone()),
        Tipe::Penunjuk(dalam) => match dalam.as_ref() {
            Tipe::Struktur(nama) => Ok(nama.clone()),
            lain => Err(galat(format!(
                "akses bidang hanya berlaku untuk struct atau *struct, ditemukan *{}",
                lain.nama()
            ))),
        },
        lain => Err(galat(format!(
            "akses bidang hanya berlaku untuk struct, ditemukan {}",
            lain.nama()
        ))),
    }
}

fn jenis_ekspresi(ekspresi: &Ekspresi) -> &'static str {
    match ekspresi {
        Ekspresi::Angka(_) => "angka",
        Ekspresi::Teks(_) => "teks",
        Ekspresi::Logika(_) => "logika",
        Ekspresi::Kosong => "kosong",
        Ekspresi::Identitas(_) => "identitas",
        Ekspresi::Daftar(_) => "daftar",
        Ekspresi::Kamus(_) => "kamus",
        Ekspresi::Struktur { .. } => "literal struct",
        Ekspresi::Indeks { .. } => "indeks",
        Ekspresi::Alamat(_) => "alamat",
        Ekspresi::Deref(_) => "dereference",
        Ekspresi::Negasi(_) => "negasi",
        Ekspresi::Tidak(_) => "tidak",
        Ekspresi::BitTidak(_) => "bit tidak",
        Ekspresi::OperasiBiner { .. } => "operasi biner",
        Ekspresi::PanggilFungsi { .. } => "pemanggilan",
        Ekspresi::Kondisional { .. } => "kondisional",
        Ekspresi::FungsiAnonim { .. } => "fungsi anonim",
    }
}

fn alamat_slot(indeks: usize) -> i64 {
    -8 * (indeks as i64 + 1)
}

struct Global {
    label: String,
    tipe: Tipe,
}

/// Penghasil assembly untuk satu unit kompilasi.
struct Penghasil {
    teks: String,
    rodata: String,
    bss: String,
    nomor_label: usize,
    nomor_teks: usize,
    fungsi: HashMap<String, usize>,
    tanda_tangan: HashMap<String, TandaTangan>,
    global: HashMap<String, Global>,
    global_urut: Vec<String>,
    struktur: PetaStruktur,
    modul_berkas: bool,
    ada_utama: bool,
}

pub(super) fn hasilkan(
    program: &[Pernyataan],
    tanda_tangan: &HashMap<String, TandaTangan>,
    tipe_global: &HashMap<String, Tipe>,
    struktur: &PetaStruktur,
) -> Result<String, Galat> {
    let modul_berkas = program
        .iter()
        .any(|pernyataan| matches!(pernyataan, Pernyataan::Impor(nama) if nama == "svara:berkas"));
    let mut penghasil = Penghasil {
        teks: String::new(),
        rodata: String::new(),
        bss: String::new(),
        nomor_label: 0,
        nomor_teks: 0,
        fungsi: HashMap::new(),
        tanda_tangan: tanda_tangan.clone(),
        global: HashMap::new(),
        global_urut: Vec::new(),
        struktur: struktur.clone(),
        modul_berkas,
        ada_utama: false,
    };

    let mut fungsi = Vec::new();
    let mut level_atas = Vec::new();

    for pernyataan in program {
        match pernyataan {
            Pernyataan::DeklarasiFungsi {
                nama,
                parameter,
                blok,
                ..
            } => {
                if penghasil.fungsi.contains_key(nama) {
                    return Err(galat(format!(
                        "fungsi '{}' dideklarasikan lebih dari sekali",
                        nama
                    )));
                }
                penghasil.fungsi.insert(nama.clone(), parameter.len());
                if nama == "utama" {
                    penghasil.ada_utama = true;
                }
                fungsi.push((nama.as_str(), parameter.as_slice(), blok.as_slice()));
            }
            Pernyataan::DeklarasiStruktur { .. } => {}
            lain => level_atas.push(lain),
        }
    }

    let mut deklarasi_global = Vec::new();
    for pernyataan in program {
        if let Pernyataan::DeklarasiVariabel { nama, .. }
        | Pernyataan::DeklarasiTetap { nama, .. } = pernyataan
        {
            if penghasil.fungsi.contains_key(nama) {
                return Err(galat(format!(
                    "variabel global '{}' tidak boleh memakai nama fungsi",
                    nama
                )));
            }
            if penghasil.global.contains_key(nama) {
                return Err(galat(format!(
                    "variabel global '{}' dideklarasikan lebih dari sekali",
                    nama
                )));
            }
            let tipe = tipe_global.get(nama).cloned().ok_or_else(|| {
                galat(format!(
                    "tipe variabel global '{}' tidak diketahui compiler",
                    nama
                ))
            })?;
            let label = format!("__svara_global_{}", penghasil.global_urut.len());
            penghasil
                .global
                .insert(nama.clone(), Global { label, tipe });
            penghasil.global_urut.push(nama.clone());
            deklarasi_global.push(pernyataan);
        }
    }

    let ada_pernyataan_lain = level_atas.iter().any(|pernyataan| {
        !matches!(
            pernyataan,
            Pernyataan::DeklarasiVariabel { .. } | Pernyataan::DeklarasiTetap { .. }
        )
    });
    if penghasil.ada_utama && ada_pernyataan_lain {
        return Err(galat(
            "program yang mendefinisikan fungsi 'utama' tidak boleh memiliki pernyataan di level atas selain deklarasi variabel",
        ));
    }

    if penghasil.ada_utama {
        let aritas = penghasil.fungsi.get("utama").copied().unwrap_or(0);
        if aritas != 0 {
            return Err(galat(
                "fungsi 'utama' pada backend natif tidak boleh memiliki parameter",
            ));
        }
    }

    for (nama, parameter, blok) in fungsi {
        let tanda = if nama == "utama" {
            TandaTangan {
                parameter: Vec::new(),
                kembali: Tipe::Bilangan,
            }
        } else {
            penghasil
                .tanda_tangan
                .get(nama)
                .cloned()
                .unwrap_or_else(|| TandaTangan {
                    parameter: vec![Tipe::Bilangan; parameter.len()],
                    kembali: Tipe::Bilangan,
                })
        };
        penghasil.kompilasi_fungsi(
            &format!("__svara_fn_{}", nama),
            parameter,
            &tanda.parameter,
            blok,
            tanda.kembali,
        )?;
    }

    if penghasil.ada_utama {
        if !deklarasi_global.is_empty() {
            penghasil.kompilasi_init_global(&deklarasi_global)?;
        }
    } else {
        penghasil.kompilasi_utama_tanpa_parameter(&level_atas)?;
    }

    penghasil.emit_titik_masuk();
    penghasil.emit_runtime();
    penghasil.emit_global();

    let mut hasil = String::new();
    hasil.push_str(".text\n");
    hasil.push_str(&penghasil.teks);
    hasil.push_str(&penghasil.rodata);
    hasil.push_str(&penghasil.bss);
    hasil.push_str(".section .note.GNU-stack,\"\",@progbits\n");
    Ok(hasil)
}

impl Penghasil {
    fn label_baru(&mut self, awalan: &str) -> String {
        let nomor = self.nomor_label;
        self.nomor_label += 1;
        format!(".Lsvara_{}_{}", awalan, nomor)
    }

    fn simpan_teks(&mut self, teks: &str) -> String {
        let label = format!("__svara_teks_{}", self.nomor_teks);
        self.nomor_teks += 1;

        let _ = writeln!(self.rodata, "  .align 8");
        let _ = writeln!(self.rodata, "{}:", label);
        let _ = writeln!(self.rodata, "  .quad {}", teks.len());

        if teks.is_empty() {
            let _ = writeln!(self.rodata, "  .byte 0");
        } else {
            let bytes = teks
                .as_bytes()
                .iter()
                .map(|b| b.to_string())
                .collect::<Vec<_>>()
                .join(", ");
            let _ = writeln!(self.rodata, "  .byte {}", bytes);
        }

        label
    }

    fn kompilasi_fungsi(
        &mut self,
        label: &str,
        parameter: &[Parameter],
        tipe_parameter: &[Tipe],
        blok: &[Pernyataan],
        tipe_kembali: Tipe,
    ) -> Result<(), Galat> {
        if parameter.len() > 6 {
            return Err(galat(format!(
                "fungsi '{}' memiliki {} parameter; backend natif mendukung maksimal 6",
                label.trim_start_matches("__svara_fn_"),
                parameter.len()
            )));
        }

        for parameter in parameter {
            if parameter.bawaan.is_some() {
                return Err(galat(format!(
                    "parameter bawaan '{}' belum didukung backend natif",
                    parameter.nama
                )));
            }
        }

        let label_kembali = self.label_baru("kembali");
        let mut konteks = Konteks::baru(
            label_kembali.clone(),
            parameter,
            tipe_parameter,
            tipe_kembali.clone(),
        );
        let mut isi = String::new();

        for pernyataan in blok {
            self.kompilasi_pernyataan(pernyataan, &mut konteks, &mut isi)?;
        }

        let jumlah_slot = konteks.slot_berikut;
        self.bungkus_fungsi(
            label,
            parameter,
            jumlah_slot,
            &isi,
            &label_kembali,
            tipe_kembali,
        );
        Ok(())
    }

    fn kompilasi_utama_tanpa_parameter(&mut self, pernyataan: &[&Pernyataan]) -> Result<(), Galat> {
        let label_kembali = self.label_baru("kembali");
        let mut konteks = Konteks::baru(label_kembali.clone(), &[], &[], Tipe::Bilangan);
        konteks.level_atas = true;
        let mut isi = String::new();

        for pernyataan in pernyataan {
            self.kompilasi_pernyataan(pernyataan, &mut konteks, &mut isi)?;
        }

        let jumlah_slot = konteks.slot_berikut;
        self.bungkus_fungsi(
            "__svara_utama",
            &[],
            jumlah_slot,
            &isi,
            &label_kembali,
            Tipe::Bilangan,
        );
        Ok(())
    }

    fn kompilasi_init_global(&mut self, pernyataan: &[&Pernyataan]) -> Result<(), Galat> {
        let label_kembali = self.label_baru("kembali");
        let mut konteks = Konteks::baru(label_kembali.clone(), &[], &[], Tipe::Bilangan);
        konteks.level_atas = true;
        let mut isi = String::new();

        for pernyataan in pernyataan {
            self.kompilasi_pernyataan(pernyataan, &mut konteks, &mut isi)?;
        }

        let jumlah_slot = konteks.slot_berikut;
        self.bungkus_fungsi(
            "__svara_init_global",
            &[],
            jumlah_slot,
            &isi,
            &label_kembali,
            Tipe::Bilangan,
        );
        Ok(())
    }

    fn bungkus_fungsi(
        &mut self,
        label: &str,
        parameter: &[Parameter],
        jumlah_slot: usize,
        isi: &str,
        label_kembali: &str,
        tipe_kembali: Tipe,
    ) {
        let ukuran_frame = (jumlah_slot * 8).div_ceil(16) * 16;
        let register = ["%rdi", "%rsi", "%rdx", "%rcx", "%r8", "%r9"];

        let _ = writeln!(self.teks, "{}:", label);
        let _ = writeln!(self.teks, "  push %rbp");
        let _ = writeln!(self.teks, "  mov %rsp, %rbp");
        if ukuran_frame > 0 {
            let _ = writeln!(self.teks, "  sub ${}, %rsp", ukuran_frame);
        }

        for (indeks, _) in parameter.iter().enumerate() {
            let _ = writeln!(
                self.teks,
                "  mov {}, {}(%rbp)",
                register[indeks],
                alamat_slot(indeks)
            );
        }

        self.teks.push_str(isi);
        match tipe_kembali {
            Tipe::Teks => {
                let _ = writeln!(self.teks, "  lea __svara_teks_kosong(%rip), %rax");
            }
            Tipe::Daftar | Tipe::DaftarTeks => {
                let _ = writeln!(self.teks, "  lea __svara_daftar_kosong(%rip), %rax");
            }
            _ => {
                let _ = writeln!(self.teks, "  mov $0, %rax");
            }
        }
        let _ = writeln!(self.teks, "{}:", label_kembali);
        let _ = writeln!(self.teks, "  leave");
        let _ = writeln!(self.teks, "  ret");
    }

    fn kompilasi_blok(
        &mut self,
        blok: &[Pernyataan],
        konteks: &mut Konteks,
        keluaran: &mut String,
        buka_lingkup: bool,
    ) -> Result<(), Galat> {
        let level_atas_lama = konteks.level_atas;
        if buka_lingkup {
            konteks.lingkup.push(HashSet::new());
            konteks.level_atas = false;
        }

        for pernyataan in blok {
            self.kompilasi_pernyataan(pernyataan, konteks, keluaran)?;
        }

        if buka_lingkup {
            konteks.tutup_lingkup();
            konteks.level_atas = level_atas_lama;
        }

        Ok(())
    }

    fn kompilasi_pernyataan(
        &mut self,
        pernyataan: &Pernyataan,
        konteks: &mut Konteks,
        keluaran: &mut String,
    ) -> Result<(), Galat> {
        match pernyataan {
            Pernyataan::DeklarasiStruktur { .. } => {}
            Pernyataan::Impor(nama) => {
                if nama != "svara:berkas" {
                    return Err(galat(format!(
                        "modul '{}' belum didukung backend natif; hanya 'svara:berkas'",
                        nama
                    )));
                }
            }
            Pernyataan::DeklarasiTetap { nama, nilai, tipe }
            | Pernyataan::DeklarasiVariabel { nama, nilai, tipe } => {
                let diharapkan = match tipe {
                    Some(anotasi) => Some(resolusi(anotasi, &self.struktur)?),
                    None => None,
                };
                let tipe =
                    self.kompilasi_dengan_harapan(nilai, diharapkan.as_ref(), konteks, keluaran)?;
                if tipe == Tipe::Kosong {
                    return Err(galat(format!(
                        "variabel '{}' tidak bisa diisi nilai kosong",
                        nama
                    )));
                }
                if let Some(diharapkan) = &diharapkan
                    && !cocok(&tipe, diharapkan)
                {
                    return Err(galat(format!(
                        "variabel '{}' bertipe {}, diberi nilai {}",
                        nama,
                        diharapkan.nama(),
                        tipe.nama()
                    )));
                }
                let tipe = diharapkan.unwrap_or(tipe);
                if konteks.level_atas {
                    let global = self.global.get(nama).ok_or_else(|| {
                        galat(format!(
                            "variabel '{}' bukan variabel global yang terdaftar",
                            nama
                        ))
                    })?;
                    if !cocok(&tipe, &global.tipe) {
                        return Err(galat(format!(
                            "variabel global '{}' bertipe {}, diberi nilai {}",
                            nama,
                            global.tipe.nama(),
                            tipe.nama()
                        )));
                    }
                    let label = global.label.clone();
                    let _ = writeln!(keluaran, "  mov %rax, {}(%rip)", label);
                    return Ok(());
                }
                konteks.deklarasikan(nama, tipe)?;
                let indeks = konteks
                    .cari_slot(nama)
                    .expect("slot baru selalu bisa ditemukan")
                    .indeks;
                let _ = writeln!(keluaran, "  mov %rax, {}(%rbp)", alamat_slot(indeks));
            }
            Pernyataan::UbahVariabel { nama, nilai } => {
                let global = self
                    .global
                    .get(nama)
                    .map(|global| (global.label.clone(), global.tipe.clone()));
                let tipe_lama = match &global {
                    Some((_, tipe)) => tipe.clone(),
                    None => konteks.cari_tipe(nama).ok_or_else(|| {
                        galat(format!("variabel '{}' belum dideklarasikan", nama))
                    })?,
                };
                let tipe_baru = self.kompilasi_ekspresi(nilai, konteks, keluaran)?;
                if !cocok(&tipe_baru, &tipe_lama) {
                    return Err(galat(format!(
                        "variabel '{}' bertipe {}, tidak bisa diisi {}",
                        nama,
                        tipe_lama.nama(),
                        tipe_baru.nama()
                    )));
                }
                if let Some((label, _)) = global {
                    let _ = writeln!(keluaran, "  mov %rax, {}(%rip)", label);
                } else {
                    let indeks = konteks
                        .cari_slot(nama)
                        .expect("variabel yang dicari sudah terbukti ada")
                        .indeks;
                    let _ = writeln!(keluaran, "  mov %rax, {}(%rbp)", alamat_slot(indeks));
                }
            }
            Pernyataan::UbahIndeks {
                objek,
                indeks,
                nilai,
            } => {
                self.kompilasi_ubah_indeks(objek, indeks, nilai, konteks, keluaran)?;
            }
            Pernyataan::UbahDeref { penunjuk, nilai } => {
                self.kompilasi_ubah_deref(penunjuk, nilai, konteks, keluaran)?;
            }
            Pernyataan::Ekspresi(ekspresi) => {
                self.kompilasi_ekspresi(ekspresi, konteks, keluaran)?;
            }
            Pernyataan::Jika {
                kondisi,
                blok_jika,
                blok_selainnya,
            } => {
                let tipe = self.kompilasi_ekspresi(kondisi, konteks, keluaran)?;
                if tipe != Tipe::Logika {
                    return Err(galat(format!(
                        "kondisi 'jika' harus logika, ditemukan {}",
                        tipe.nama()
                    )));
                }

                let label_selainnya = self.label_baru("selainnya");
                let label_akhir = self.label_baru("akhir");
                let _ = writeln!(keluaran, "  test %rax, %rax");
                let _ = writeln!(keluaran, "  jz {}", label_selainnya);
                self.kompilasi_blok(blok_jika, konteks, keluaran, true)?;
                let _ = writeln!(keluaran, "  jmp {}", label_akhir);
                let _ = writeln!(keluaran, "{}:", label_selainnya);
                if let Some(blok) = blok_selainnya {
                    self.kompilasi_blok(blok, konteks, keluaran, true)?;
                }
                let _ = writeln!(keluaran, "{}:", label_akhir);
            }
            Pernyataan::Pilih {
                nilai,
                kasus,
                bawaan,
            } => {
                let tipe_target = self.kompilasi_ekspresi(nilai, konteks, keluaran)?;
                if !matches!(tipe_target, Tipe::Bilangan | Tipe::Logika | Tipe::Teks) {
                    return Err(galat(format!(
                        "'pilih' natif hanya mendukung bilangan, logika, dan teks, ditemukan {}",
                        tipe_target.nama()
                    )));
                }

                let slot_target = konteks.ambil_slot();
                let _ = writeln!(keluaran, "  mov %rax, {}(%rbp)", alamat_slot(slot_target));

                let label_bawaan = self.label_baru("pilih_bawaan");
                let label_akhir = self.label_baru("pilih_akhir");
                let mut label_kasus = Vec::with_capacity(kasus.len());

                for kasus in kasus {
                    let label = self.label_baru("kasus");
                    label_kasus.push(label.clone());

                    for pola in &kasus.pola {
                        let tipe_pola = self.kompilasi_ekspresi(pola, konteks, keluaran)?;
                        if tipe_pola != tipe_target {
                            return Err(galat(format!(
                                "pola 'pilih' bertipe {}, sedangkan target bertipe {}",
                                tipe_pola.nama(),
                                tipe_target.nama()
                            )));
                        }

                        let _ =
                            writeln!(keluaran, "  mov {}(%rbp), %rcx", alamat_slot(slot_target));
                        if tipe_target == Tipe::Teks {
                            let _ = writeln!(keluaran, "  mov %rcx, %rdi");
                            let _ = writeln!(keluaran, "  mov %rax, %rsi");
                            let _ = writeln!(keluaran, "  call __svara_teks_sama");
                            let _ = writeln!(keluaran, "  test %rax, %rax");
                            let _ = writeln!(keluaran, "  jnz {}", label);
                        } else {
                            let _ = writeln!(keluaran, "  cmp %rax, %rcx");
                            let _ = writeln!(keluaran, "  je {}", label);
                        }
                    }
                }

                let tujuan_tidak_cocok = if bawaan.is_some() {
                    &label_bawaan
                } else {
                    &label_akhir
                };
                let _ = writeln!(keluaran, "  jmp {}", tujuan_tidak_cocok);

                for (kasus, label) in kasus.iter().zip(label_kasus.iter()) {
                    let _ = writeln!(keluaran, "{}:", label);
                    self.kompilasi_blok(&kasus.blok, konteks, keluaran, true)?;
                    let _ = writeln!(keluaran, "  jmp {}", label_akhir);
                }

                if let Some(blok) = bawaan {
                    let _ = writeln!(keluaran, "{}:", label_bawaan);
                    self.kompilasi_blok(blok, konteks, keluaran, true)?;
                }

                let _ = writeln!(keluaran, "{}:", label_akhir);
            }
            Pernyataan::UntukDalam {
                nama,
                nama_indeks,
                iterable,
                blok,
            } => {
                let adalah_rentang = matches!(
                    iterable,
                    Ekspresi::PanggilFungsi { nama, .. } if nama == "rentang"
                );
                if !adalah_rentang {
                    self.kompilasi_untuk_daftar(
                        nama,
                        nama_indeks.as_deref(),
                        iterable,
                        blok,
                        konteks,
                        keluaran,
                    )?;
                    return Ok(());
                }

                if nama_indeks.is_some() {
                    return Err(galat(
                        "'untuk ... dalam rentang(...)' dengan indeks belum didukung backend natif",
                    ));
                }

                let argumen = match iterable {
                    Ekspresi::PanggilFungsi { nama, argumen } if nama == "rentang" => argumen,
                    _ => unreachable!("iterable 'rentang' sudah diperiksa"),
                };

                if argumen.is_empty() || argumen.len() > 3 {
                    return Err(galat(format!(
                        "'rentang' pada backend natif membutuhkan 1 sampai 3 argumen, diberikan {}",
                        argumen.len()
                    )));
                }

                konteks.lingkup.push(HashSet::new());

                let slot_mulai = konteks.ambil_slot();
                let slot_akhir = konteks.ambil_slot();
                let slot_langkah = konteks.ambil_slot();

                let simpan_bilangan = |penghasil: &mut Penghasil,
                                       nilai: &Ekspresi,
                                       slot: usize,
                                       konteks: &mut Konteks,
                                       keluaran: &mut String|
                 -> Result<(), Galat> {
                    let tipe = penghasil.kompilasi_ekspresi(nilai, konteks, keluaran)?;
                    if tipe != Tipe::Bilangan {
                        return Err(galat(format!(
                            "batas 'rentang' harus bilangan, ditemukan {}",
                            tipe.nama()
                        )));
                    }
                    let _ = writeln!(keluaran, "  mov %rax, {}(%rbp)", alamat_slot(slot));
                    Ok(())
                };

                if argumen.len() == 1 {
                    let _ = writeln!(keluaran, "  mov $0, %rax");
                    let _ = writeln!(keluaran, "  mov %rax, {}(%rbp)", alamat_slot(slot_mulai));
                    simpan_bilangan(self, &argumen[0], slot_akhir, konteks, keluaran)?;
                    let _ = writeln!(keluaran, "  mov $1, %rax");
                    let _ = writeln!(keluaran, "  mov %rax, {}(%rbp)", alamat_slot(slot_langkah));
                } else {
                    simpan_bilangan(self, &argumen[0], slot_mulai, konteks, keluaran)?;
                    simpan_bilangan(self, &argumen[1], slot_akhir, konteks, keluaran)?;
                    if argumen.len() == 3 {
                        simpan_bilangan(self, &argumen[2], slot_langkah, konteks, keluaran)?;
                    } else {
                        let _ = writeln!(keluaran, "  mov $1, %rax");
                        let _ =
                            writeln!(keluaran, "  mov %rax, {}(%rbp)", alamat_slot(slot_langkah));
                    }
                }

                let label_langkah_aman = self.label_baru("rentang_aman");
                let _ = writeln!(keluaran, "  mov {}(%rbp), %rax", alamat_slot(slot_langkah));
                let _ = writeln!(keluaran, "  test %rax, %rax");
                let _ = writeln!(keluaran, "  jne {}", label_langkah_aman);
                let _ = writeln!(keluaran, "  call __svara_galat_langkah");
                let _ = writeln!(keluaran, "{}:", label_langkah_aman);

                konteks.deklarasikan(nama, Tipe::Bilangan)?;
                let slot_variabel = konteks
                    .cari_slot(nama)
                    .expect("variabel perulangan baru saja dideklarasikan")
                    .indeks;
                let _ = writeln!(keluaran, "  mov {}(%rbp), %rax", alamat_slot(slot_mulai));
                let _ = writeln!(keluaran, "  mov %rax, {}(%rbp)", alamat_slot(slot_variabel));

                let label_mulai = self.label_baru("rentang");
                let label_langkah = self.label_baru("rentang_langkah");
                let label_akhir = self.label_baru("rentang_akhir");
                let label_negatif = self.label_baru("rentang_negatif");
                let label_badan = self.label_baru("rentang_badan");

                let _ = writeln!(keluaran, "{}:", label_mulai);
                let _ = writeln!(keluaran, "  mov {}(%rbp), %rax", alamat_slot(slot_langkah));
                let _ = writeln!(keluaran, "  test %rax, %rax");
                let _ = writeln!(keluaran, "  js {}", label_negatif);
                let _ = writeln!(keluaran, "  mov {}(%rbp), %rcx", alamat_slot(slot_variabel));
                let _ = writeln!(keluaran, "  mov {}(%rbp), %rax", alamat_slot(slot_akhir));
                let _ = writeln!(keluaran, "  cmp %rax, %rcx");
                let _ = writeln!(keluaran, "  jge {}", label_akhir);
                let _ = writeln!(keluaran, "  jmp {}", label_badan);

                let _ = writeln!(keluaran, "{}:", label_negatif);
                let _ = writeln!(keluaran, "  mov {}(%rbp), %rcx", alamat_slot(slot_variabel));
                let _ = writeln!(keluaran, "  mov {}(%rbp), %rax", alamat_slot(slot_akhir));
                let _ = writeln!(keluaran, "  cmp %rax, %rcx");
                let _ = writeln!(keluaran, "  jle {}", label_akhir);

                let _ = writeln!(keluaran, "{}:", label_badan);
                konteks
                    .perulangan
                    .push((label_langkah.clone(), label_akhir.clone()));
                self.kompilasi_blok(blok, konteks, keluaran, true)?;
                konteks.perulangan.pop();

                let _ = writeln!(keluaran, "{}:", label_langkah);
                let _ = writeln!(keluaran, "  mov {}(%rbp), %rax", alamat_slot(slot_variabel));
                let _ = writeln!(keluaran, "  mov {}(%rbp), %rcx", alamat_slot(slot_langkah));
                let _ = writeln!(keluaran, "  add %rcx, %rax");
                let _ = writeln!(keluaran, "  mov %rax, {}(%rbp)", alamat_slot(slot_variabel));
                let _ = writeln!(keluaran, "  jmp {}", label_mulai);
                let _ = writeln!(keluaran, "{}:", label_akhir);

                konteks.tutup_lingkup();
            }
            Pernyataan::Ulang { kondisi, blok } => {
                let label_mulai = self.label_baru("ulang");
                let label_akhir = self.label_baru("akhir");
                let _ = writeln!(keluaran, "{}:", label_mulai);
                let tipe = self.kompilasi_ekspresi(kondisi, konteks, keluaran)?;
                if tipe != Tipe::Logika {
                    return Err(galat(format!(
                        "kondisi 'ulang' harus logika, ditemukan {}",
                        tipe.nama()
                    )));
                }
                let _ = writeln!(keluaran, "  test %rax, %rax");
                let _ = writeln!(keluaran, "  jz {}", label_akhir);
                konteks
                    .perulangan
                    .push((label_mulai.clone(), label_akhir.clone()));
                self.kompilasi_blok(blok, konteks, keluaran, true)?;
                konteks.perulangan.pop();
                let _ = writeln!(keluaran, "  jmp {}", label_mulai);
                let _ = writeln!(keluaran, "{}:", label_akhir);
            }
            Pernyataan::Untuk {
                inisialisasi,
                kondisi,
                langkah,
                blok,
            } => {
                let level_atas_lama = konteks.level_atas;
                konteks.level_atas = false;
                konteks.lingkup.push(HashSet::new());
                if let Some(inisialisasi) = inisialisasi {
                    self.kompilasi_pernyataan(inisialisasi.as_ref(), konteks, keluaran)?;
                }

                let label_mulai = self.label_baru("untuk");
                let label_langkah = self.label_baru("langkah");
                let label_akhir = self.label_baru("akhir");
                let _ = writeln!(keluaran, "{}:", label_mulai);

                if let Some(kondisi) = kondisi {
                    let tipe = self.kompilasi_ekspresi(kondisi, konteks, keluaran)?;
                    if tipe != Tipe::Logika {
                        return Err(galat(format!(
                            "kondisi 'untuk' harus logika, ditemukan {}",
                            tipe.nama()
                        )));
                    }
                    let _ = writeln!(keluaran, "  test %rax, %rax");
                    let _ = writeln!(keluaran, "  jz {}", label_akhir);
                }

                konteks
                    .perulangan
                    .push((label_langkah.clone(), label_akhir.clone()));
                self.kompilasi_blok(blok, konteks, keluaran, true)?;
                konteks.perulangan.pop();

                let _ = writeln!(keluaran, "{}:", label_langkah);
                if let Some(langkah) = langkah {
                    self.kompilasi_pernyataan(langkah.as_ref(), konteks, keluaran)?;
                }
                let _ = writeln!(keluaran, "  jmp {}", label_mulai);
                let _ = writeln!(keluaran, "{}:", label_akhir);
                konteks.tutup_lingkup();
                konteks.level_atas = level_atas_lama;
            }
            Pernyataan::Kembali(nilai) => {
                match nilai {
                    Some(ekspresi) => {
                        let tipe = self.kompilasi_ekspresi(ekspresi, konteks, keluaran)?;
                        if !cocok(&tipe, &konteks.tipe_kembali) {
                            return Err(galat(format!(
                                "fungsi ini mengembalikan {}, ditemukan {}",
                                konteks.tipe_kembali.nama(),
                                tipe.nama()
                            )));
                        }
                    }
                    None => {
                        if !matches!(konteks.tipe_kembali, Tipe::Bilangan | Tipe::Kosong) {
                            return Err(galat(format!(
                                "fungsi bertipe {} harus mengembalikan nilai",
                                konteks.tipe_kembali.nama()
                            )));
                        }
                        if konteks.tipe_kembali == Tipe::Bilangan {
                            let _ = writeln!(keluaran, "  mov $0, %rax");
                        }
                    }
                }
                let _ = writeln!(keluaran, "  jmp {}", konteks.label_kembali);
            }
            Pernyataan::Hentikan => {
                let (_, label_akhir) =
                    konteks.perulangan.last().cloned().ok_or_else(|| {
                        galat("'hentikan' hanya boleh berada di dalam perulangan")
                    })?;
                let _ = writeln!(keluaran, "  jmp {}", label_akhir);
            }
            Pernyataan::Lanjut => {
                let (label_lanjut, _) = konteks
                    .perulangan
                    .last()
                    .cloned()
                    .ok_or_else(|| galat("'lanjut' hanya boleh berada di dalam perulangan"))?;
                let _ = writeln!(keluaran, "  jmp {}", label_lanjut);
            }
            Pernyataan::DeklarasiFungsi { .. } => {
                return Err(galat(
                    "fungsi bersarang belum didukung backend natif; pindahkan deklarasi ke level atas",
                ));
            }
            lain => {
                return Err(galat(format!(
                    "pernyataan '{}' belum didukung backend natif",
                    nama_pernyataan(lain)
                )));
            }
        }

        Ok(())
    }

    fn kompilasi_ekspresi(
        &mut self,
        ekspresi: &Ekspresi,
        konteks: &mut Konteks,
        keluaran: &mut String,
    ) -> Result<Tipe, Galat> {
        match ekspresi {
            Ekspresi::Angka(angka) => {
                let nilai = bulat_literal(*angka)?;
                if (i32::MIN as i64..=i32::MAX as i64).contains(&nilai) {
                    let _ = writeln!(keluaran, "  mov ${}, %rax", nilai);
                } else {
                    let _ = writeln!(keluaran, "  movabs ${}, %rax", nilai);
                }
                Ok(Tipe::Bilangan)
            }
            Ekspresi::Teks(teks) => {
                let label = self.simpan_teks(teks);
                let _ = writeln!(keluaran, "  lea {}(%rip), %rax", label);
                Ok(Tipe::Teks)
            }
            Ekspresi::Logika(nilai) => {
                let _ = writeln!(keluaran, "  mov ${}, %rax", i32::from(*nilai));
                Ok(Tipe::Logika)
            }
            Ekspresi::Kosong => Err(galat("nilai 'kosong' belum didukung backend natif")),
            Ekspresi::Identitas(nama) => {
                if let Some(slot) = konteks.cari_slot(nama) {
                    let _ = writeln!(keluaran, "  mov {}(%rbp), %rax", alamat_slot(slot.indeks));
                    return Ok(slot.tipe.clone());
                }
                if let Some(global) = self.global.get(nama) {
                    let _ = writeln!(keluaran, "  mov {}(%rip), %rax", global.label);
                    return Ok(global.tipe.clone());
                }
                Err(galat(format!("variabel '{}' belum dideklarasikan", nama)))
            }
            Ekspresi::Negasi(ekspresi) => {
                let tipe = self.kompilasi_ekspresi(ekspresi, konteks, keluaran)?;
                if tipe != Tipe::Bilangan {
                    return Err(galat(format!(
                        "operator '-' hanya berlaku untuk bilangan, ditemukan {}",
                        tipe.nama()
                    )));
                }
                let _ = writeln!(keluaran, "  neg %rax");
                Ok(Tipe::Bilangan)
            }
            Ekspresi::Tidak(ekspresi) => {
                let tipe = self.kompilasi_ekspresi(ekspresi, konteks, keluaran)?;
                if tipe != Tipe::Logika {
                    return Err(galat(format!(
                        "operator 'tidak' hanya berlaku untuk logika, ditemukan {}",
                        tipe.nama()
                    )));
                }
                let _ = writeln!(keluaran, "  test %rax, %rax");
                let _ = writeln!(keluaran, "  sete %al");
                let _ = writeln!(keluaran, "  movzbq %al, %rax");
                Ok(Tipe::Logika)
            }
            Ekspresi::OperasiBiner {
                kiri,
                operator,
                kanan,
            } => self.kompilasi_biner(kiri, operator, kanan, konteks, keluaran),
            Ekspresi::PanggilFungsi { nama, argumen } => {
                self.kompilasi_panggil(nama, argumen, konteks, keluaran)
            }
            Ekspresi::Kondisional {
                kondisi,
                jika_benar,
                jika_salah,
            } => {
                let tipe_kondisi = self.kompilasi_ekspresi(kondisi, konteks, keluaran)?;
                if tipe_kondisi != Tipe::Logika {
                    return Err(galat(format!(
                        "kondisi ekspresi '?:' harus logika, ditemukan {}",
                        tipe_kondisi.nama()
                    )));
                }

                let label_salah = self.label_baru("salah");
                let label_akhir = self.label_baru("akhir");
                let _ = writeln!(keluaran, "  test %rax, %rax");
                let _ = writeln!(keluaran, "  jz {}", label_salah);
                let tipe_benar = self.kompilasi_ekspresi(jika_benar, konteks, keluaran)?;
                let _ = writeln!(keluaran, "  jmp {}", label_akhir);
                let _ = writeln!(keluaran, "{}:", label_salah);
                let tipe_salah = self.kompilasi_ekspresi(jika_salah, konteks, keluaran)?;
                let _ = writeln!(keluaran, "{}:", label_akhir);

                if tipe_benar != tipe_salah {
                    return Err(galat(format!(
                        "cabang '?:' bertipe berbeda: {} dan {}",
                        tipe_benar.nama(),
                        tipe_salah.nama()
                    )));
                }
                if tipe_benar == Tipe::Kosong {
                    return Err(galat("cabang '?:' tidak boleh bernilai kosong"));
                }
                Ok(tipe_benar)
            }
            Ekspresi::Daftar(isi) => self.kompilasi_daftar(isi, konteks, keluaran),
            Ekspresi::Indeks { objek, indeks } => {
                self.kompilasi_indeks(objek, indeks, konteks, keluaran)
            }
            Ekspresi::Struktur { nama, bidang } => {
                self.kompilasi_struktur(nama, bidang, konteks, keluaran)
            }
            Ekspresi::Alamat(ekspresi) => self.kompilasi_alamat(ekspresi, konteks, keluaran),
            Ekspresi::Deref(ekspresi) => self.kompilasi_deref(ekspresi, konteks, keluaran),
            Ekspresi::BitTidak(ekspresi) => {
                let tipe = self.kompilasi_ekspresi(ekspresi, konteks, keluaran)?;
                if tipe != Tipe::Bilangan {
                    return Err(galat(format!(
                        "operator '~' hanya berlaku untuk bilangan, ditemukan {}",
                        tipe.nama()
                    )));
                }
                let _ = writeln!(keluaran, "  not %rax");
                Ok(Tipe::Bilangan)
            }
            Ekspresi::Kamus(_) => Err(galat(
                "kamus belum didukung backend natif; hanya daftar bilangan yang tersedia",
            )),
            Ekspresi::FungsiAnonim { .. } => Err(galat(
                "closure dan fungsi anonim belum didukung backend natif",
            )),
        }
    }

    fn kompilasi_biner(
        &mut self,
        kiri: &Ekspresi,
        operator: &OperatorBiner,
        kanan: &Ekspresi,
        konteks: &mut Konteks,
        keluaran: &mut String,
    ) -> Result<Tipe, Galat> {
        match operator {
            OperatorBiner::Dan => {
                let tipe = self.kompilasi_ekspresi(kiri, konteks, keluaran)?;
                if tipe != Tipe::Logika {
                    return Err(galat("operator 'dan' membutuhkan logika di kedua sisi"));
                }
                let label_salah = self.label_baru("dan_salah");
                let label_akhir = self.label_baru("dan_akhir");
                let _ = writeln!(keluaran, "  test %rax, %rax");
                let _ = writeln!(keluaran, "  jz {}", label_salah);
                let tipe = self.kompilasi_ekspresi(kanan, konteks, keluaran)?;
                if tipe != Tipe::Logika {
                    return Err(galat("operator 'dan' membutuhkan logika di kedua sisi"));
                }
                let _ = writeln!(keluaran, "  test %rax, %rax");
                let _ = writeln!(keluaran, "  jz {}", label_salah);
                let _ = writeln!(keluaran, "  mov $1, %rax");
                let _ = writeln!(keluaran, "  jmp {}", label_akhir);
                let _ = writeln!(keluaran, "{}:", label_salah);
                let _ = writeln!(keluaran, "  mov $0, %rax");
                let _ = writeln!(keluaran, "{}:", label_akhir);
                Ok(Tipe::Logika)
            }
            OperatorBiner::Atau => {
                let tipe = self.kompilasi_ekspresi(kiri, konteks, keluaran)?;
                if tipe != Tipe::Logika {
                    return Err(galat("operator 'atau' membutuhkan logika di kedua sisi"));
                }
                let label_benar = self.label_baru("atau_benar");
                let label_akhir = self.label_baru("atau_akhir");
                let _ = writeln!(keluaran, "  test %rax, %rax");
                let _ = writeln!(keluaran, "  jnz {}", label_benar);
                let tipe = self.kompilasi_ekspresi(kanan, konteks, keluaran)?;
                if tipe != Tipe::Logika {
                    return Err(galat("operator 'atau' membutuhkan logika di kedua sisi"));
                }
                let _ = writeln!(keluaran, "  test %rax, %rax");
                let _ = writeln!(keluaran, "  jnz {}", label_benar);
                let _ = writeln!(keluaran, "  mov $0, %rax");
                let _ = writeln!(keluaran, "  jmp {}", label_akhir);
                let _ = writeln!(keluaran, "{}:", label_benar);
                let _ = writeln!(keluaran, "  mov $1, %rax");
                let _ = writeln!(keluaran, "{}:", label_akhir);
                Ok(Tipe::Logika)
            }
            OperatorBiner::GabungKosong => Err(galat(
                "operator '??' belum didukung backend natif karena tidak ada nilai null",
            )),
            OperatorBiner::SamaSama
            | OperatorBiner::TidakSama
            | OperatorBiner::LebihBesar
            | OperatorBiner::LebihKecil
            | OperatorBiner::LebihBesarSama
            | OperatorBiner::LebihKecilSama => {
                let tipe_kiri = self.kompilasi_ekspresi(kiri, konteks, keluaran)?;
                if !matches!(
                    tipe_kiri,
                    Tipe::Bilangan | Tipe::U8 | Tipe::Logika | Tipe::Teks | Tipe::Penunjuk(_)
                ) {
                    return Err(galat(format!(
                        "perbandingan hanya mendukung bilangan, logika, teks, dan pointer, ditemukan {}",
                        tipe_kiri.nama()
                    )));
                }
                self.dorong(konteks, keluaran);
                let tipe_kanan = self.kompilasi_ekspresi(kanan, konteks, keluaran)?;
                if !cocok(&tipe_kanan, &tipe_kiri) {
                    return Err(galat(format!(
                        "perbandingan membutuhkan tipe yang sama, ditemukan {} dan {}",
                        tipe_kiri.nama(),
                        tipe_kanan.nama()
                    )));
                }
                self.tarik(konteks, keluaran);

                if tipe_kiri == Tipe::Teks {
                    let _ = writeln!(keluaran, "  mov %rcx, %rdi");
                    let _ = writeln!(keluaran, "  mov %rax, %rsi");
                    if matches!(operator, OperatorBiner::SamaSama | OperatorBiner::TidakSama) {
                        let _ = writeln!(keluaran, "  call __svara_teks_sama");
                        if matches!(operator, OperatorBiner::TidakSama) {
                            let _ = writeln!(keluaran, "  xor $1, %rax");
                        }
                        return Ok(Tipe::Logika);
                    }

                    let instruksi = match operator {
                        OperatorBiner::LebihBesar => "setg",
                        OperatorBiner::LebihKecil => "setl",
                        OperatorBiner::LebihBesarSama => "setge",
                        OperatorBiner::LebihKecilSama => "setle",
                        _ => unreachable!("cabang perbandingan teks sudah disaring"),
                    };
                    let _ = writeln!(keluaran, "  call __svara_teks_banding");
                    let _ = writeln!(keluaran, "  cmp $0, %rax");
                    let _ = writeln!(keluaran, "  {} %al", instruksi);
                    let _ = writeln!(keluaran, "  movzbq %al, %rax");
                    return Ok(Tipe::Logika);
                }

                let instruksi = match operator {
                    OperatorBiner::SamaSama => "sete",
                    OperatorBiner::TidakSama => "setne",
                    OperatorBiner::LebihBesar => "setg",
                    OperatorBiner::LebihKecil => "setl",
                    OperatorBiner::LebihBesarSama => "setge",
                    OperatorBiner::LebihKecilSama => "setle",
                    _ => unreachable!("cabang perbandingan sudah disaring"),
                };
                let _ = writeln!(keluaran, "  cmp %rax, %rcx");
                let _ = writeln!(keluaran, "  {} %al", instruksi);
                let _ = writeln!(keluaran, "  movzbq %al, %rax");
                Ok(Tipe::Logika)
            }
            OperatorBiner::Tambah => {
                let tipe_kiri = self.kompilasi_ekspresi(kiri, konteks, keluaran)?;
                self.dorong(konteks, keluaran);
                let tipe_kanan = self.kompilasi_ekspresi(kanan, konteks, keluaran)?;
                self.tarik(konteks, keluaran);

                if tipe_kiri == Tipe::Teks || tipe_kanan == Tipe::Teks {
                    // Nilai kiri di %rcx, kanan di %rax. Simpan kanan di %r8
                    // (dipertahankan oleh helper konversi), lalu ubah kedua
                    // sisi menjadi teks sebelum digabungkan.
                    let _ = writeln!(keluaran, "  mov %rax, %r8");
                    let _ = writeln!(keluaran, "  mov %rcx, %rax");
                    self.ubah_ke_teks(tipe_kiri, keluaran)?;
                    let _ = writeln!(keluaran, "  push %rax");
                    let _ = writeln!(keluaran, "  push %rax");
                    konteks.tumpukan += 2;
                    let _ = writeln!(keluaran, "  mov %r8, %rax");
                    self.ubah_ke_teks(tipe_kanan, keluaran)?;
                    let _ = writeln!(keluaran, "  mov %rax, %rsi");
                    let _ = writeln!(keluaran, "  pop %rdi");
                    let _ = writeln!(keluaran, "  add $8, %rsp");
                    konteks.tumpukan -= 2;
                    let _ = writeln!(keluaran, "  call __svara_gabung_teks");
                    return Ok(Tipe::Teks);
                }

                if let Tipe::Penunjuk(dalam) = &tipe_kiri {
                    let ukuran = self.ukuran_data(dalam)?;
                    let _ = writeln!(keluaran, "  imul ${}, %rax", ukuran);
                    let _ = writeln!(keluaran, "  add %rcx, %rax");
                    return Ok(tipe_kiri);
                }
                if let Tipe::Penunjuk(dalam) = &tipe_kanan {
                    let ukuran = self.ukuran_data(dalam)?;
                    let _ = writeln!(keluaran, "  imul ${}, %rcx", ukuran);
                    let _ = writeln!(keluaran, "  add %rcx, %rax");
                    return Ok(tipe_kanan);
                }
                if !matches!(tipe_kiri, Tipe::Bilangan | Tipe::U8) {
                    return Err(galat(format!(
                        "operator aritmetika membutuhkan bilangan, ditemukan {}",
                        tipe_kiri.nama()
                    )));
                }
                if !matches!(tipe_kanan, Tipe::Bilangan | Tipe::U8) {
                    return Err(galat(format!(
                        "operator aritmetika membutuhkan bilangan, ditemukan {}",
                        tipe_kanan.nama()
                    )));
                }
                let _ = writeln!(keluaran, "  add %rcx, %rax");
                Ok(Tipe::Bilangan)
            }
            OperatorBiner::Kurang
            | OperatorBiner::Kali
            | OperatorBiner::Bagi
            | OperatorBiner::Modulo
            | OperatorBiner::Pangkat => {
                let tipe_kiri = self.kompilasi_ekspresi(kiri, konteks, keluaran)?;
                if !matches!(tipe_kiri, Tipe::Bilangan | Tipe::U8 | Tipe::Penunjuk(_)) {
                    return Err(galat(format!(
                        "operator aritmetika membutuhkan bilangan, ditemukan {}",
                        tipe_kiri.nama()
                    )));
                }
                self.dorong(konteks, keluaran);
                let tipe_kanan = self.kompilasi_ekspresi(kanan, konteks, keluaran)?;
                self.tarik(konteks, keluaran);

                if matches!(operator, OperatorBiner::Kurang)
                    && let Tipe::Penunjuk(dalam) = &tipe_kiri
                {
                    if matches!(tipe_kanan, Tipe::Penunjuk(_)) {
                        let ukuran = self.ukuran_data(dalam)?;
                        let _ = writeln!(keluaran, "  sub %rax, %rcx");
                        let _ = writeln!(keluaran, "  mov %rcx, %rax");
                        if ukuran != 1 {
                            let _ = writeln!(keluaran, "  cqto");
                            let _ = writeln!(keluaran, "  mov ${}, %rcx", ukuran);
                            let _ = writeln!(keluaran, "  idiv %rcx");
                        }
                        return Ok(Tipe::Bilangan);
                    }
                    if !matches!(tipe_kanan, Tipe::Bilangan | Tipe::U8) {
                        return Err(galat(format!(
                            "pengurangan pointer membutuhkan bilangan, ditemukan {}",
                            tipe_kanan.nama()
                        )));
                    }
                    let ukuran = self.ukuran_data(dalam)?;
                    let _ = writeln!(keluaran, "  imul ${}, %rax", ukuran);
                    let _ = writeln!(keluaran, "  sub %rax, %rcx");
                    let _ = writeln!(keluaran, "  mov %rcx, %rax");
                    return Ok(tipe_kiri);
                }

                if !matches!(tipe_kanan, Tipe::Bilangan | Tipe::U8) {
                    return Err(galat(format!(
                        "operator aritmetika membutuhkan bilangan, ditemukan {}",
                        tipe_kanan.nama()
                    )));
                }

                match operator {
                    OperatorBiner::Kurang => {
                        let _ = writeln!(keluaran, "  sub %rax, %rcx");
                        let _ = writeln!(keluaran, "  mov %rcx, %rax");
                    }
                    OperatorBiner::Kali => {
                        let _ = writeln!(keluaran, "  imul %rcx, %rax");
                    }
                    OperatorBiner::Bagi => {
                        let label_aman = self.label_baru("bagi");
                        let _ = writeln!(keluaran, "  test %rax, %rax");
                        let _ = writeln!(keluaran, "  jne {}", label_aman);
                        let _ = writeln!(keluaran, "  call __svara_galat_nol");
                        let _ = writeln!(keluaran, "{}:", label_aman);
                        let _ = writeln!(keluaran, "  mov %rax, %r8");
                        let _ = writeln!(keluaran, "  mov %rcx, %rax");
                        let _ = writeln!(keluaran, "  cqto");
                        let _ = writeln!(keluaran, "  idiv %r8");
                    }
                    OperatorBiner::Modulo => {
                        let label_aman = self.label_baru("modulo");
                        let _ = writeln!(keluaran, "  test %rax, %rax");
                        let _ = writeln!(keluaran, "  jne {}", label_aman);
                        let _ = writeln!(keluaran, "  call __svara_galat_nol");
                        let _ = writeln!(keluaran, "{}:", label_aman);
                        let _ = writeln!(keluaran, "  mov %rax, %r8");
                        let _ = writeln!(keluaran, "  mov %rcx, %rax");
                        let _ = writeln!(keluaran, "  cqto");
                        let _ = writeln!(keluaran, "  idiv %r8");
                        let _ = writeln!(keluaran, "  mov %rdx, %rax");
                    }
                    OperatorBiner::Pangkat => {
                        let _ = writeln!(keluaran, "  mov %rcx, %rdi");
                        let _ = writeln!(keluaran, "  mov %rax, %rsi");
                        let _ = writeln!(keluaran, "  call __svara_pangkat");
                    }
                    _ => unreachable!("cabang aritmetika sudah disaring"),
                }

                Ok(Tipe::Bilangan)
            }
            OperatorBiner::BitDan
            | OperatorBiner::BitAtau
            | OperatorBiner::BitXor
            | OperatorBiner::GeserKiri
            | OperatorBiner::GeserKanan => {
                let tipe_kiri = self.kompilasi_ekspresi(kiri, konteks, keluaran)?;
                if tipe_kiri != Tipe::Bilangan {
                    return Err(galat(format!(
                        "operator bitwise membutuhkan bilangan, ditemukan {}",
                        tipe_kiri.nama()
                    )));
                }
                self.dorong(konteks, keluaran);
                let tipe_kanan = self.kompilasi_ekspresi(kanan, konteks, keluaran)?;
                if tipe_kanan != Tipe::Bilangan {
                    return Err(galat(format!(
                        "operator bitwise membutuhkan bilangan, ditemukan {}",
                        tipe_kanan.nama()
                    )));
                }
                self.tarik(konteks, keluaran);
                match operator {
                    OperatorBiner::BitDan => {
                        let _ = writeln!(keluaran, "  and %rcx, %rax");
                    }
                    OperatorBiner::BitAtau => {
                        let _ = writeln!(keluaran, "  or %rcx, %rax");
                    }
                    OperatorBiner::BitXor => {
                        let _ = writeln!(keluaran, "  xor %rcx, %rax");
                    }
                    OperatorBiner::GeserKiri => {
                        let _ = writeln!(keluaran, "  mov %rax, %r8");
                        let _ = writeln!(keluaran, "  mov %rcx, %rax");
                        let _ = writeln!(keluaran, "  mov %r8, %rcx");
                        let _ = writeln!(keluaran, "  shl %cl, %rax");
                    }
                    OperatorBiner::GeserKanan => {
                        let _ = writeln!(keluaran, "  mov %rax, %r8");
                        let _ = writeln!(keluaran, "  mov %rcx, %rax");
                        let _ = writeln!(keluaran, "  mov %r8, %rcx");
                        let _ = writeln!(keluaran, "  shr %cl, %rax");
                    }
                    _ => unreachable!("cabang bitwise sudah disaring"),
                }
                Ok(Tipe::Bilangan)
            }
        }
    }

    fn ukuran_data(&self, tipe: &Tipe) -> Result<usize, Galat> {
        match tipe {
            Tipe::Array(panjang, elemen) => Ok(panjang * elemen.ukuran_elemen()),
            Tipe::Struktur(nama) => ukuran_struktur(nama, &self.struktur, &mut Vec::new()),
            lain => Ok(lain.ukuran_nilai()),
        }
    }

    fn kompilasi_dengan_harapan(
        &mut self,
        ekspresi: &Ekspresi,
        harapan: Option<&Tipe>,
        konteks: &mut Konteks,
        keluaran: &mut String,
    ) -> Result<Tipe, Galat> {
        if let Some(Tipe::Array(panjang, elemen)) = harapan {
            match ekspresi {
                Ekspresi::Daftar(isi) => {
                    return self.kompilasi_array_literal(isi, *panjang, elemen, konteks, keluaran);
                }
                Ekspresi::Angka(nilai) if *nilai == 0.0 => {
                    return self.kompilasi_array_nol(*panjang, elemen, keluaran);
                }
                _ => {}
            }
        }
        self.kompilasi_ekspresi(ekspresi, konteks, keluaran)
    }

    fn kompilasi_array_literal(
        &mut self,
        isi: &[Ekspresi],
        panjang: usize,
        elemen: &Tipe,
        konteks: &mut Konteks,
        keluaran: &mut String,
    ) -> Result<Tipe, Galat> {
        if isi.len() != panjang {
            return Err(galat(format!(
                "array bertipe [{}]{} membutuhkan {} elemen, diberikan {}",
                panjang,
                elemen.nama(),
                panjang,
                isi.len()
            )));
        }
        let ukuran_elemen = elemen.ukuran_elemen();
        let total = panjang * ukuran_elemen;
        let _ = writeln!(keluaran, "  mov ${}, %rdi", total);
        let _ = writeln!(keluaran, "  call __svara_alokasi");
        self.dorong(konteks, keluaran);

        for (indeks, nilai) in isi.iter().enumerate() {
            let tipe = self.kompilasi_dengan_harapan(nilai, Some(elemen), konteks, keluaran)?;
            if !cocok(&tipe, elemen) {
                return Err(galat(format!(
                    "elemen ke-{} array harus {}, ditemukan {}",
                    indeks + 1,
                    elemen.nama(),
                    tipe.nama()
                )));
            }
            let _ = writeln!(keluaran, "  mov (%rsp), %r8");
            self.emit_simpan(&tipe, &format!("{}(%r8)", indeks * ukuran_elemen), keluaran);
        }

        let _ = writeln!(keluaran, "  pop %rax");
        konteks.tumpukan -= 1;
        Ok(Tipe::Array(panjang, Box::new(elemen.clone())))
    }

    fn kompilasi_array_nol(
        &mut self,
        panjang: usize,
        elemen: &Tipe,
        keluaran: &mut String,
    ) -> Result<Tipe, Galat> {
        let total = panjang * elemen.ukuran_elemen();
        let _ = writeln!(keluaran, "  mov ${}, %rdi", total);
        let _ = writeln!(keluaran, "  call __svara_alokasi");
        let _ = writeln!(keluaran, "  mov %rax, %r8");
        let _ = writeln!(keluaran, "  mov %rax, %rdi");
        let _ = writeln!(keluaran, "  mov ${}, %rcx", total);
        let _ = writeln!(keluaran, "  xor %eax, %eax");
        let _ = writeln!(keluaran, "  rep stosb");
        let _ = writeln!(keluaran, "  mov %r8, %rax");
        Ok(Tipe::Array(panjang, Box::new(elemen.clone())))
    }

    fn bidang_info(&self, nama_struktur: &str, nama_bidang: &str) -> Result<(Tipe, usize), Galat> {
        let tata = tata_letak(nama_struktur, &self.struktur, &mut Vec::new())?;
        tata.iter()
            .find(|(nama, _, _)| nama == nama_bidang)
            .map(|(_, tipe, offset)| (tipe.clone(), *offset))
            .ok_or_else(|| {
                galat(format!(
                    "struct '{}' tidak memiliki bidang '{}'",
                    nama_struktur, nama_bidang
                ))
            })
    }

    fn emit_muat(&self, tipe: &Tipe, alamat: &str, keluaran: &mut String) {
        if tipe.ukuran_nilai() == 1 {
            let _ = writeln!(keluaran, "  movzbl {}, %eax", alamat);
        } else {
            let _ = writeln!(keluaran, "  mov {}, %rax", alamat);
        }
    }

    fn emit_simpan(&self, tipe: &Tipe, alamat: &str, keluaran: &mut String) {
        if tipe.ukuran_nilai() == 1 {
            let _ = writeln!(keluaran, "  mov %al, {}", alamat);
        } else {
            let _ = writeln!(keluaran, "  mov %rax, {}", alamat);
        }
    }

    fn kompilasi_struktur(
        &mut self,
        nama: &str,
        bidang: &[(String, Ekspresi)],
        konteks: &mut Konteks,
        keluaran: &mut String,
    ) -> Result<Tipe, Galat> {
        let tata = tata_letak(nama, &self.struktur, &mut Vec::new())?;
        let ukuran = ukuran_struktur(nama, &self.struktur, &mut Vec::new())?;
        for (nama_bidang, _) in bidang {
            if !tata.iter().any(|(nama, _, _)| nama == nama_bidang) {
                return Err(galat(format!(
                    "struct '{}' tidak memiliki bidang '{}'",
                    nama, nama_bidang
                )));
            }
        }

        let _ = writeln!(keluaran, "  mov ${}, %rdi", ukuran);
        let _ = writeln!(keluaran, "  call __svara_alokasi");
        let _ = writeln!(keluaran, "  mov %rax, %r8");
        let _ = writeln!(keluaran, "  mov %rax, %rdi");
        let _ = writeln!(keluaran, "  mov ${}, %rcx", ukuran);
        let _ = writeln!(keluaran, "  xor %eax, %eax");
        let _ = writeln!(keluaran, "  rep stosb");
        let _ = writeln!(keluaran, "  mov %r8, %rax");
        self.dorong(konteks, keluaran);

        for (nama_bidang, nilai) in bidang {
            let (tipe_bidang, offset) = self.bidang_info(nama, nama_bidang)?;
            let tipe =
                self.kompilasi_dengan_harapan(nilai, Some(&tipe_bidang), konteks, keluaran)?;
            if !cocok(&tipe, &tipe_bidang) {
                return Err(galat(format!(
                    "bidang '{}.{}' bertipe {}, diberi nilai {}",
                    nama,
                    nama_bidang,
                    tipe_bidang.nama(),
                    tipe.nama()
                )));
            }
            let _ = writeln!(keluaran, "  mov (%rsp), %r8");
            self.emit_simpan(&tipe_bidang, &format!("{}(%r8)", offset), keluaran);
        }

        let _ = writeln!(keluaran, "  pop %rax");
        konteks.tumpukan -= 1;
        Ok(Tipe::Struktur(nama.to_string()))
    }

    fn kompilasi_alamat(
        &mut self,
        ekspresi: &Ekspresi,
        konteks: &mut Konteks,
        keluaran: &mut String,
    ) -> Result<Tipe, Galat> {
        match ekspresi {
            Ekspresi::Identitas(nama) => {
                if let Some(slot) = konteks.cari_slot(nama) {
                    let tipe = slot.tipe.clone();
                    if matches!(tipe, Tipe::Struktur(_) | Tipe::Array(_, _)) {
                        let _ =
                            writeln!(keluaran, "  mov {}(%rbp), %rax", alamat_slot(slot.indeks));
                    } else {
                        let _ =
                            writeln!(keluaran, "  lea {}(%rbp), %rax", alamat_slot(slot.indeks));
                    }
                    return Ok(Tipe::Penunjuk(Box::new(tipe)));
                }
                if let Some(global) = self.global.get(nama) {
                    let tipe = global.tipe.clone();
                    if matches!(tipe, Tipe::Struktur(_) | Tipe::Array(_, _)) {
                        let _ = writeln!(keluaran, "  mov {}(%rip), %rax", global.label);
                    } else {
                        let _ = writeln!(keluaran, "  lea {}(%rip), %rax", global.label);
                    }
                    return Ok(Tipe::Penunjuk(Box::new(tipe)));
                }
                Err(galat(format!("variabel '{}' belum dideklarasikan", nama)))
            }
            Ekspresi::Deref(dalam) => {
                let tipe = self.kompilasi_ekspresi(dalam, konteks, keluaran)?;
                match tipe {
                    Tipe::Penunjuk(pointee) => Ok(*pointee),
                    lain => Err(galat(format!(
                        "operator '&' pada dereference membutuhkan pointer, ditemukan {}",
                        lain.nama()
                    ))),
                }
            }
            Ekspresi::Indeks { objek, indeks } => {
                if let Ekspresi::Teks(nama_bidang) = indeks.as_ref() {
                    let tipe_objek = self.kompilasi_ekspresi(objek, konteks, keluaran)?;
                    let nama_struktur = nama_struktur_dari(&tipe_objek)?;
                    let (tipe_bidang, offset) = self.bidang_info(&nama_struktur, nama_bidang)?;
                    let _ = writeln!(keluaran, "  add ${}, %rax", offset);
                    // Bidang agregat (struct/array) disimpan sebagai pointer,
                    // sama seperti variabel agregat. Alamat bidang berarti
                    // pointer yang tersimpan di slot tersebut.
                    if matches!(tipe_bidang, Tipe::Struktur(_) | Tipe::Array(_, _)) {
                        let _ = writeln!(keluaran, "  mov (%rax), %rax");
                    }
                    return Ok(Tipe::Penunjuk(Box::new(tipe_bidang)));
                }
                let (elemen, _) = self.kompilasi_alamat_index(objek, indeks, konteks, keluaran)?;
                Ok(Tipe::Penunjuk(Box::new(elemen)))
            }
            lain => Err(galat(format!(
                "operator alamat '&' belum mendukung ekspresi {}",
                jenis_ekspresi(lain)
            ))),
        }
    }

    /// Hitung alamat elemen array dan kembalikan tipe elemen serta tipe objek.
    fn kompilasi_alamat_index(
        &mut self,
        objek: &Ekspresi,
        indeks: &Ekspresi,
        konteks: &mut Konteks,
        keluaran: &mut String,
    ) -> Result<(Tipe, Tipe), Galat> {
        let tipe_objek = self.kompilasi_ekspresi(objek, konteks, keluaran)?;
        let elemen = match &tipe_objek {
            Tipe::Array(_, elemen) => (**elemen).clone(),
            Tipe::Penunjuk(dalam) => match dalam.as_ref() {
                Tipe::Array(_, elemen) => (**elemen).clone(),
                lain => {
                    return Err(galat(format!(
                        "indeks pointer ini hanya mendukung array, ditemukan *{}",
                        lain.nama()
                    )));
                }
            },
            lain => {
                return Err(galat(format!(
                    "alamat indeks hanya mendukung array tetap, ditemukan {}",
                    lain.nama()
                )));
            }
        };
        self.dorong(konteks, keluaran);
        let tipe_indeks = self.kompilasi_ekspresi(indeks, konteks, keluaran)?;
        if !matches!(tipe_indeks, Tipe::Bilangan | Tipe::U8) {
            return Err(galat(format!(
                "indeks array harus bilangan, ditemukan {}",
                tipe_indeks.nama()
            )));
        }
        self.tarik(konteks, keluaran);
        let ukuran = elemen.ukuran_elemen();
        let _ = writeln!(keluaran, "  imul ${}, %rax", ukuran);
        let _ = writeln!(keluaran, "  add %rcx, %rax");
        Ok((elemen, tipe_objek))
    }

    fn kompilasi_deref(
        &mut self,
        ekspresi: &Ekspresi,
        konteks: &mut Konteks,
        keluaran: &mut String,
    ) -> Result<Tipe, Galat> {
        let tipe = self.kompilasi_ekspresi(ekspresi, konteks, keluaran)?;
        match tipe {
            Tipe::Penunjuk(dalam) => {
                if matches!(dalam.as_ref(), Tipe::U8 | Tipe::Logika) {
                    let _ = writeln!(keluaran, "  movzbl (%rax), %eax");
                } else if matches!(dalam.as_ref(), Tipe::Bilangan | Tipe::Penunjuk(_)) {
                    let _ = writeln!(keluaran, "  mov (%rax), %rax");
                }
                Ok(*dalam)
            }
            lain => Err(galat(format!(
                "operator '*' membutuhkan pointer, ditemukan {}",
                lain.nama()
            ))),
        }
    }

    fn kompilasi_ubah_deref(
        &mut self,
        penunjuk: &Ekspresi,
        nilai: &Ekspresi,
        konteks: &mut Konteks,
        keluaran: &mut String,
    ) -> Result<(), Galat> {
        let tipe_penunjuk = self.kompilasi_ekspresi(penunjuk, konteks, keluaran)?;
        let pointee = match tipe_penunjuk {
            Tipe::Penunjuk(dalam) => *dalam,
            lain => {
                return Err(galat(format!(
                    "penugasan dereference membutuhkan pointer, ditemukan {}",
                    lain.nama()
                )));
            }
        };
        self.dorong(konteks, keluaran);
        let tipe_nilai = self.kompilasi_dengan_harapan(nilai, Some(&pointee), konteks, keluaran)?;
        if !cocok(&tipe_nilai, &pointee) {
            return Err(galat(format!(
                "nilai yang disimpan lewat pointer harus {}, ditemukan {}",
                pointee.nama(),
                tipe_nilai.nama()
            )));
        }
        self.tarik(konteks, keluaran);
        let _ = writeln!(keluaran, "  mov %rcx, %r8");
        self.emit_simpan(&pointee, "(%r8)", keluaran);
        Ok(())
    }

    fn kompilasi_syscall(
        &mut self,
        nomor: Option<i64>,
        argumen: &[Ekspresi],
        konteks: &mut Konteks,
        keluaran: &mut String,
    ) -> Result<Tipe, Galat> {
        let mut jumlah = 0;
        if let Some(nomor) = nomor {
            let _ = writeln!(keluaran, "  mov ${}, %rax", nomor);
            self.dorong(konteks, keluaran);
            jumlah += 1;
        }
        for argumen in argumen {
            let tipe = self.kompilasi_ekspresi(argumen, konteks, keluaran)?;
            if !matches!(
                tipe,
                Tipe::Bilangan | Tipe::U8 | Tipe::Logika | Tipe::Penunjuk(_) | Tipe::Array(_, _)
            ) {
                return Err(galat(format!(
                    "argumen syscall harus bilangan atau pointer, ditemukan {}",
                    tipe.nama()
                )));
            }
            self.dorong(konteks, keluaran);
            jumlah += 1;
        }

        let padding = if konteks.tumpukan % 2 == 1 {
            let _ = writeln!(keluaran, "  sub $8, %rsp");
            konteks.tumpukan += 1;
            1
        } else {
            0
        };
        let register = ["%rax", "%rdi", "%rsi", "%rdx", "%r10", "%r8", "%r9"];
        for (indeks, register) in register.iter().enumerate().take(jumlah) {
            let offset = (padding + jumlah - 1 - indeks) * 8;
            let _ = writeln!(keluaran, "  mov {}(%rsp), {}", offset, register);
        }
        let _ = writeln!(keluaran, "  syscall");
        let total = jumlah + padding;
        let _ = writeln!(keluaran, "  add ${}, %rsp", total * 8);
        konteks.tumpukan -= total;
        Ok(Tipe::Bilangan)
    }

    fn kompilasi_panggil(
        &mut self,
        nama: &str,
        argumen: &[Ekspresi],
        konteks: &mut Konteks,
        keluaran: &mut String,
    ) -> Result<Tipe, Galat> {
        if nama == "cetak" {
            return self.kompilasi_cetak(argumen, konteks, keluaran);
        }

        if nama == "jumlah_argumen" {
            if !argumen.is_empty() {
                return Err(galat("'jumlah_argumen' tidak menerima argumen"));
            }
            let _ = writeln!(keluaran, "  mov __svara_argc(%rip), %rax");
            return Ok(Tipe::Bilangan);
        }

        if nama == "ke_penunjuk" {
            if argumen.len() != 1 {
                return Err(galat("'ke_penunjuk' membutuhkan 1 argumen"));
            }
            let tipe = self.kompilasi_ekspresi(&argumen[0], konteks, keluaran)?;
            if !matches!(tipe, Tipe::Bilangan | Tipe::Penunjuk(_)) {
                return Err(galat(format!(
                    "'ke_penunjuk' membutuhkan bilangan atau pointer, ditemukan {}",
                    tipe.nama()
                )));
            }
            return Ok(Tipe::Penunjuk(Box::new(Tipe::U8)));
        }

        if nama == "ke_bilangan" {
            if argumen.len() != 1 {
                return Err(galat("'ke_bilangan' membutuhkan 1 argumen"));
            }
            let tipe = self.kompilasi_ekspresi(&argumen[0], konteks, keluaran)?;
            if !matches!(
                tipe,
                Tipe::Bilangan | Tipe::U8 | Tipe::Penunjuk(_) | Tipe::Array(_, _)
            ) {
                return Err(galat(format!(
                    "'ke_bilangan' membutuhkan bilangan atau pointer, ditemukan {}",
                    tipe.nama()
                )));
            }
            return Ok(Tipe::Bilangan);
        }

        if nama == "argumen_mentah" {
            if argumen.len() != 1 {
                return Err(galat("'argumen_mentah' membutuhkan 1 argumen indeks"));
            }
            let tipe = self.kompilasi_ekspresi(&argumen[0], konteks, keluaran)?;
            if !matches!(tipe, Tipe::Bilangan | Tipe::U8) {
                return Err(galat(format!(
                    "indeks 'argumen_mentah' harus bilangan, ditemukan {}",
                    tipe.nama()
                )));
            }
            let kosong = self.label_baru("argv_kosong");
            let selesai = self.label_baru("argv_selesai");
            let _ = writeln!(keluaran, "  mov __svara_argc(%rip), %rcx");
            let _ = writeln!(keluaran, "  cmp %rcx, %rax");
            let _ = writeln!(keluaran, "  jae {}", kosong);
            let _ = writeln!(keluaran, "  mov __svara_argv(%rip), %rcx");
            let _ = writeln!(keluaran, "  mov (%rcx,%rax,8), %rax");
            let _ = writeln!(keluaran, "  jmp {}", selesai);
            let _ = writeln!(keluaran, "{}:", kosong);
            let _ = writeln!(keluaran, "  xor %rax, %rax");
            let _ = writeln!(keluaran, "{}:", selesai);
            return Ok(Tipe::Penunjuk(Box::new(Tipe::U8)));
        }

        if nama == "chmod" {
            if argumen.len() != 2 {
                return Err(galat("'chmod' membutuhkan 2 argumen (jalur, mode)"));
            }
            let tipe_jalur = self.kompilasi_ekspresi(&argumen[0], konteks, keluaran)?;
            if !matches!(tipe_jalur, Tipe::Penunjuk(_)) {
                return Err(galat(format!(
                    "jalur 'chmod' harus pointer, ditemukan {}",
                    tipe_jalur.nama()
                )));
            }
            self.dorong(konteks, keluaran);
            let tipe_mode = self.kompilasi_ekspresi(&argumen[1], konteks, keluaran)?;
            if !matches!(tipe_mode, Tipe::Bilangan | Tipe::U8) {
                return Err(galat(format!(
                    "mode 'chmod' harus bilangan, ditemukan {}",
                    tipe_mode.nama()
                )));
            }
            let _ = writeln!(keluaran, "  mov %rax, %rsi");
            let _ = writeln!(keluaran, "  pop %rdi");
            konteks.tumpukan -= 1;
            let _ = writeln!(keluaran, "  mov $90, %rax");
            let _ = writeln!(keluaran, "  syscall");
            return Ok(Tipe::Bilangan);
        }

        if nama == "alok" {
            if argumen.len() != 1 {
                return Err(galat("'alok' membutuhkan 1 argumen ukuran"));
            }
            let tipe = self.kompilasi_ekspresi(&argumen[0], konteks, keluaran)?;
            if !matches!(tipe, Tipe::Bilangan | Tipe::U8) {
                return Err(galat(format!(
                    "ukuran 'alok' harus bilangan, ditemukan {}",
                    tipe.nama()
                )));
            }
            let _ = writeln!(keluaran, "  mov %rax, %rdi");
            let _ = writeln!(keluaran, "  call __svara_alokasi");
            return Ok(Tipe::Penunjuk(Box::new(Tipe::U8)));
        }

        if nama == "syscall" {
            if argumen.len() != 7 {
                return Err(galat(format!(
                    "'syscall' membutuhkan 7 argumen (nomor + 6), diberikan {}",
                    argumen.len()
                )));
            }
            return self.kompilasi_syscall(None, argumen, konteks, keluaran);
        }

        if matches!(nama, "baca" | "tulis" | "tutup") {
            let aritas = if nama == "tutup" { 1 } else { 3 };
            if argumen.len() != aritas {
                return Err(galat(format!(
                    "'{}' membutuhkan {} argumen, diberikan {}",
                    nama,
                    aritas,
                    argumen.len()
                )));
            }
            let nomor = match nama {
                "baca" => 0,
                "tulis" => 1,
                "tutup" => 3,
                _ => unreachable!("nama syscall sudah disaring"),
            };
            return self.kompilasi_syscall(Some(nomor), argumen, konteks, keluaran);
        }

        if nama == "mmap" {
            if argumen.len() != 6 {
                return Err(galat(format!(
                    "'mmap' membutuhkan 6 argumen, diberikan {}",
                    argumen.len()
                )));
            }
            self.kompilasi_syscall(Some(9), argumen, konteks, keluaran)?;
            return Ok(Tipe::Penunjuk(Box::new(Tipe::U8)));
        }

        if nama == "buka" {
            if argumen.len() != 3 {
                return Err(galat(format!(
                    "'buka' membutuhkan 3 argumen (jalur, flag, mode), diberikan {}",
                    argumen.len()
                )));
            }
            let tipe_jalur = self.kompilasi_ekspresi(&argumen[0], konteks, keluaran)?;
            match tipe_jalur {
                Tipe::Teks => {
                    let _ = writeln!(keluaran, "  call __svara_jalur_salin");
                }
                Tipe::Penunjuk(dalam) if matches!(dalam.as_ref(), Tipe::U8) => {}
                lain => {
                    return Err(galat(format!(
                        "jalur 'buka' harus teks atau *u8, ditemukan {}",
                        lain.nama()
                    )));
                }
            }
            self.dorong(konteks, keluaran);
            let tipe_flag = self.kompilasi_ekspresi(&argumen[1], konteks, keluaran)?;
            if !matches!(tipe_flag, Tipe::Bilangan | Tipe::U8) {
                return Err(galat(format!(
                    "flag 'buka' harus bilangan, ditemukan {}",
                    tipe_flag.nama()
                )));
            }
            self.dorong(konteks, keluaran);
            let tipe_mode = self.kompilasi_ekspresi(&argumen[2], konteks, keluaran)?;
            if !matches!(tipe_mode, Tipe::Bilangan | Tipe::U8) {
                return Err(galat(format!(
                    "mode 'buka' harus bilangan, ditemukan {}",
                    tipe_mode.nama()
                )));
            }
            self.dorong(konteks, keluaran);
            let padding = if konteks.tumpukan % 2 == 1 {
                let _ = writeln!(keluaran, "  sub $8, %rsp");
                konteks.tumpukan += 1;
                1
            } else {
                0
            };
            let _ = writeln!(keluaran, "  mov {}(%rsp), %rdx", padding * 8);
            let _ = writeln!(keluaran, "  mov {}(%rsp), %rsi", padding * 8 + 8);
            let _ = writeln!(keluaran, "  mov {}(%rsp), %rdi", padding * 8 + 16);
            let _ = writeln!(keluaran, "  mov $2, %rax");
            let _ = writeln!(keluaran, "  syscall");
            let total = 3 + padding;
            let _ = writeln!(keluaran, "  add ${}, %rsp", total * 8);
            konteks.tumpukan -= total;
            return Ok(Tipe::Bilangan);
        }

        if nama == "ke_teks" {
            if argumen.len() != 1 {
                return Err(galat(format!(
                    "'ke_teks' pada backend natif membutuhkan 1 argumen, diberikan {}",
                    argumen.len()
                )));
            }
            let tipe = self.kompilasi_ekspresi(&argumen[0], konteks, keluaran)?;
            self.ubah_ke_teks(tipe, keluaran)?;
            return Ok(Tipe::Teks);
        }

        if nama == "panjang" {
            if argumen.len() != 1 {
                return Err(galat(format!(
                    "'panjang' pada backend natif membutuhkan 1 argumen, diberikan {}",
                    argumen.len()
                )));
            }
            let tipe = self.kompilasi_ekspresi(&argumen[0], konteks, keluaran)?;
            if tipe == Tipe::Daftar || tipe == Tipe::DaftarTeks {
                let _ = writeln!(keluaran, "  mov (%rax), %rax");
                return Ok(Tipe::Bilangan);
            }
            if tipe != Tipe::Teks {
                return Err(galat(format!(
                    "'panjang' pada backend natif hanya mendukung teks dan daftar, ditemukan {}",
                    tipe.nama()
                )));
            }
            let _ = writeln!(keluaran, "  call __svara_panjang_teks");
            return Ok(Tipe::Bilangan);
        }

        if matches!(nama, "berisi" | "mulai_dengan" | "berakhir_dengan" | "cari") {
            if argumen.len() != 2 {
                return Err(galat(format!(
                    "'{}' pada backend natif membutuhkan 2 argumen, diberikan {}",
                    nama,
                    argumen.len()
                )));
            }
            let tipe_target = self.kompilasi_ekspresi(&argumen[0], konteks, keluaran)?;
            if tipe_target != Tipe::Teks {
                return Err(galat(format!(
                    "'{}' natif saat ini hanya mendukung teks, ditemukan {}",
                    nama,
                    tipe_target.nama()
                )));
            }
            self.dorong(konteks, keluaran);
            let tipe_sub = self.kompilasi_ekspresi(&argumen[1], konteks, keluaran)?;
            if tipe_sub != Tipe::Teks {
                return Err(galat(format!(
                    "argumen kedua '{}' harus teks, ditemukan {}",
                    nama,
                    tipe_sub.nama()
                )));
            }
            let _ = writeln!(keluaran, "  mov %rax, %rsi");
            let _ = writeln!(keluaran, "  pop %rdi");
            konteks.tumpukan -= 1;
            let helper = match nama {
                "berisi" => "__svara_teks_berisi",
                "mulai_dengan" => "__svara_teks_mulai_dengan",
                "berakhir_dengan" => "__svara_teks_berakhir_dengan",
                "cari" => "__svara_teks_cari",
                _ => unreachable!("nama pencarian teks sudah disaring"),
            };
            let _ = writeln!(keluaran, "  call {}", helper);
            return Ok(if nama == "cari" {
                Tipe::Bilangan
            } else {
                Tipe::Logika
            });
        }

        if nama == "gabung" {
            if argumen.len() != 2 {
                return Err(galat(format!(
                    "'gabung' pada backend natif membutuhkan 2 argumen, diberikan {}",
                    argumen.len()
                )));
            }
            let tipe_daftar = self.kompilasi_ekspresi(&argumen[0], konteks, keluaran)?;
            let daftar_kosong = matches!(&argumen[0], Ekspresi::Daftar(isi) if isi.is_empty());
            if tipe_daftar != Tipe::DaftarTeks && !(tipe_daftar == Tipe::Daftar && daftar_kosong) {
                return Err(galat(format!(
                    "'gabung' natif membutuhkan daftar teks, ditemukan {}",
                    tipe_daftar.nama()
                )));
            }
            self.dorong(konteks, keluaran);
            let tipe_pemisah = self.kompilasi_ekspresi(&argumen[1], konteks, keluaran)?;
            if tipe_pemisah != Tipe::Teks {
                return Err(galat(format!(
                    "pemisah 'gabung' harus teks, ditemukan {}",
                    tipe_pemisah.nama()
                )));
            }
            let _ = writeln!(keluaran, "  mov %rax, %rsi");
            let _ = writeln!(keluaran, "  pop %rdi");
            konteks.tumpukan -= 1;
            let _ = writeln!(keluaran, "  call __svara_gabung_daftar_teks");
            return Ok(Tipe::Teks);
        }

        if nama == "potong" {
            return self.kompilasi_potong(argumen, konteks, keluaran);
        }

        if nama == "kode_karakter" || nama == "karakter" {
            return self.kompilasi_karakter_bawaan(nama, argumen, konteks, keluaran);
        }

        if let Some(tipe) = self.kompilasi_berkas(nama, argumen, konteks, keluaran)? {
            return Ok(tipe);
        }

        let aritas = *self.fungsi.get(nama).ok_or_else(|| {
            galat(format!(
                "fungsi '{}' tidak ditemukan; backend natif hanya memanggil fungsi yang dideklarasikan",
                nama
            ))
        })?;

        if argumen.len() != aritas {
            return Err(galat(format!(
                "fungsi '{}' membutuhkan {} argumen, diberikan {}",
                nama,
                aritas,
                argumen.len()
            )));
        }

        if aritas > 6 {
            return Err(galat(format!(
                "fungsi '{}' memiliki {} parameter; backend natif mendukung maksimal 6",
                nama, aritas
            )));
        }

        let tanda = self
            .tanda_tangan
            .get(nama)
            .cloned()
            .unwrap_or_else(|| TandaTangan {
                parameter: vec![Tipe::Bilangan; aritas],
                kembali: Tipe::Bilangan,
            });

        for (indeks, argumen) in argumen.iter().enumerate() {
            let tipe = self.kompilasi_ekspresi(argumen, konteks, keluaran)?;
            let diharapkan = tanda.parameter[indeks].clone();
            if !cocok(&tipe, &diharapkan) {
                return Err(galat(format!(
                    "argumen ke-{} fungsi '{}' harus {}, ditemukan {}",
                    indeks + 1,
                    nama,
                    diharapkan.nama(),
                    tipe.nama()
                )));
            }
            self.dorong(konteks, keluaran);
        }

        let padding = if konteks.tumpukan % 2 == 1 {
            let _ = writeln!(keluaran, "  sub $8, %rsp");
            konteks.tumpukan += 1;
            1
        } else {
            0
        };

        let register = ["%rdi", "%rsi", "%rdx", "%rcx", "%r8", "%r9"];
        for (indeks, register) in register.iter().enumerate().take(aritas) {
            let offset = ((aritas - 1 - indeks) * 8 + padding * 8) as i64;
            let _ = writeln!(keluaran, "  mov {}(%rsp), {}", offset, register);
        }

        let _ = writeln!(keluaran, "  call __svara_fn_{}", nama);
        let total = aritas + padding;
        let _ = writeln!(keluaran, "  add ${}, %rsp", total * 8);
        konteks.tumpukan -= total;

        Ok(tanda.kembali)
    }

    /// Ubah nilai di `%rax` menjadi teks di `%rax` bila perlu.
    ///
    /// Helper ini tidak boleh merusak `%r8`, karena pemanggil
    /// `OperatorBiner::Tambah` menyimpan operand kanan di sana.
    fn ubah_ke_teks(&mut self, tipe: Tipe, keluaran: &mut String) -> Result<(), Galat> {
        match tipe {
            Tipe::Teks => Ok(()),
            Tipe::Bilangan | Tipe::U8 => {
                let _ = writeln!(keluaran, "  call __svara_bilangan_ke_teks");
                Ok(())
            }
            Tipe::Penunjuk(_) | Tipe::Array(_, _) | Tipe::Struktur(_) => Err(galat(format!(
                "nilai {} belum bisa diubah menjadi teks pada backend natif",
                tipe.nama()
            ))),
            Tipe::Logika => {
                let label_salah = self.label_baru("logika_salah");
                let label_selesai = self.label_baru("logika_teks");
                let _ = writeln!(keluaran, "  test %rax, %rax");
                let _ = writeln!(keluaran, "  jz {}", label_salah);
                let _ = writeln!(keluaran, "  lea __svara_teks_benar(%rip), %rax");
                let _ = writeln!(keluaran, "  jmp {}", label_selesai);
                let _ = writeln!(keluaran, "{}:", label_salah);
                let _ = writeln!(keluaran, "  lea __svara_teks_salah(%rip), %rax");
                let _ = writeln!(keluaran, "{}:", label_selesai);
                Ok(())
            }
            Tipe::Kosong => Err(galat(
                "nilai kosong tidak bisa diubah menjadi teks pada backend natif",
            )),
            Tipe::Daftar | Tipe::DaftarTeks => Err(galat(
                "daftar belum bisa diubah menjadi teks pada backend natif",
            )),
        }
    }

    fn kompilasi_cetak(
        &mut self,
        argumen: &[Ekspresi],
        konteks: &mut Konteks,
        keluaran: &mut String,
    ) -> Result<Tipe, Galat> {
        for (indeks, argumen) in argumen.iter().enumerate() {
            if indeks > 0 {
                self.tulis_tetap(keluaran, "__svara_spasi", 1);
            }

            let tipe = self.kompilasi_ekspresi(argumen, konteks, keluaran)?;
            match tipe {
                Tipe::Bilangan | Tipe::U8 => {
                    let _ = writeln!(keluaran, "  call __svara_cetak_bilangan");
                }
                Tipe::Penunjuk(_) | Tipe::Array(_, _) | Tipe::Struktur(_) => {
                    return Err(galat(format!(
                        "'cetak' belum mendukung nilai bertipe {}",
                        tipe.nama()
                    )));
                }
                Tipe::Logika => {
                    let _ = writeln!(keluaran, "  call __svara_cetak_logika");
                }
                Tipe::Teks => {
                    let _ = writeln!(keluaran, "  mov %rax, %rsi");
                    let _ = writeln!(keluaran, "  mov (%rsi), %rdx");
                    let _ = writeln!(keluaran, "  add $8, %rsi");
                    let _ = writeln!(keluaran, "  call __svara_tulis");
                }
                Tipe::Daftar => {
                    let _ = writeln!(keluaran, "  call __svara_cetak_daftar");
                }
                Tipe::DaftarTeks => {
                    let _ = writeln!(keluaran, "  call __svara_cetak_daftar_teks");
                }
                Tipe::Kosong => {
                    return Err(galat("'cetak' tidak bisa mencetak nilai kosong"));
                }
            }
        }

        self.tulis_tetap(keluaran, "__svara_baris", 1);
        Ok(Tipe::Kosong)
    }

    fn kompilasi_potong(
        &mut self,
        argumen: &[Ekspresi],
        konteks: &mut Konteks,
        keluaran: &mut String,
    ) -> Result<Tipe, Galat> {
        if !(2..=3).contains(&argumen.len()) {
            return Err(galat(format!(
                "'potong' membutuhkan 2 atau 3 argumen, diberikan {}",
                argumen.len()
            )));
        }

        let tipe_target = self.kompilasi_ekspresi(&argumen[0], konteks, keluaran)?;
        let helper = match tipe_target {
            Tipe::Teks => "__svara_potong_teks",
            Tipe::Daftar | Tipe::DaftarTeks => "__svara_potong_daftar",
            lain => {
                return Err(galat(format!(
                    "'potong' natif hanya mendukung teks atau daftar, ditemukan {}",
                    lain.nama()
                )));
            }
        };
        self.dorong(konteks, keluaran);

        let tipe_mulai = self.kompilasi_ekspresi(&argumen[1], konteks, keluaran)?;
        if tipe_mulai != Tipe::Bilangan {
            return Err(galat(format!(
                "posisi mulai 'potong' harus bilangan, ditemukan {}",
                tipe_mulai.nama()
            )));
        }
        self.dorong(konteks, keluaran);

        if argumen.len() == 3 {
            let tipe_akhir = self.kompilasi_ekspresi(&argumen[2], konteks, keluaran)?;
            if tipe_akhir != Tipe::Bilangan {
                return Err(galat(format!(
                    "posisi akhir 'potong' harus bilangan, ditemukan {}",
                    tipe_akhir.nama()
                )));
            }
            let _ = writeln!(keluaran, "  mov %rax, %rdx");
            let _ = writeln!(keluaran, "  pop %rsi");
            let _ = writeln!(keluaran, "  pop %rdi");
            konteks.tumpukan -= 2;
        } else {
            let _ = writeln!(keluaran, "  pop %rsi");
            let _ = writeln!(keluaran, "  pop %rdi");
            konteks.tumpukan -= 2;
            if tipe_target == Tipe::Daftar || tipe_target == Tipe::DaftarTeks {
                let _ = writeln!(keluaran, "  mov (%rdi), %rdx");
            } else {
                let _ = writeln!(keluaran, "  mov %rsi, %r8");
                let _ = writeln!(keluaran, "  mov %rdi, %rax");
                let _ = writeln!(keluaran, "  call __svara_panjang_teks");
                let _ = writeln!(keluaran, "  mov %rax, %rdx");
                let _ = writeln!(keluaran, "  mov %r8, %rsi");
            }
        }

        let _ = writeln!(keluaran, "  call {}", helper);
        Ok(tipe_target)
    }

    fn kompilasi_karakter_bawaan(
        &mut self,
        nama: &str,
        argumen: &[Ekspresi],
        konteks: &mut Konteks,
        keluaran: &mut String,
    ) -> Result<Tipe, Galat> {
        if argumen.len() != 1 {
            return Err(galat(format!(
                "'{}' pada backend natif membutuhkan 1 argumen, diberikan {}",
                nama,
                argumen.len()
            )));
        }

        let tipe = self.kompilasi_ekspresi(&argumen[0], konteks, keluaran)?;
        if nama == "kode_karakter" {
            if tipe != Tipe::Teks {
                return Err(galat(format!(
                    "argumen 'kode_karakter' harus teks, ditemukan {}",
                    tipe.nama()
                )));
            }
            let _ = writeln!(keluaran, "  mov %rax, %rdi");
            let _ = writeln!(keluaran, "  call __svara_kode_karakter");
            Ok(Tipe::Bilangan)
        } else {
            if tipe != Tipe::Bilangan {
                return Err(galat(format!(
                    "argumen 'karakter' harus bilangan, ditemukan {}",
                    tipe.nama()
                )));
            }
            let _ = writeln!(keluaran, "  mov %rax, %rdi");
            let _ = writeln!(keluaran, "  call __svara_karakter_dari_kode");
            Ok(Tipe::Teks)
        }
    }

    /// Fungsi bawaan modul `svara:berkas` yang didukung backend natif.
    fn kompilasi_berkas(
        &mut self,
        nama: &str,
        argumen: &[Ekspresi],
        konteks: &mut Konteks,
        keluaran: &mut String,
    ) -> Result<Option<Tipe>, Galat> {
        let aritas = match nama {
            "berkas_baca" | "berkas_ada" => 1,
            "berkas_tulis" | "berkas_tambah" => 2,
            _ => return Ok(None),
        };

        if !self.modul_berkas {
            return Err(galat(format!(
                "fungsi '{}' membutuhkan 'impor \"svara:berkas\"'",
                nama
            )));
        }

        if argumen.len() != aritas {
            return Err(galat(format!(
                "fungsi '{}' membutuhkan {} argumen, diberikan {}",
                nama,
                aritas,
                argumen.len()
            )));
        }

        let tipe_jalur = self.kompilasi_ekspresi(&argumen[0], konteks, keluaran)?;
        if tipe_jalur != Tipe::Teks {
            return Err(galat(format!(
                "jalur berkas untuk '{}' harus teks, ditemukan {}",
                nama,
                tipe_jalur.nama()
            )));
        }

        match nama {
            "berkas_baca" => {
                let _ = writeln!(keluaran, "  call __svara_berkas_baca");
                Ok(Some(Tipe::Teks))
            }
            "berkas_ada" => {
                let _ = writeln!(keluaran, "  call __svara_berkas_ada");
                Ok(Some(Tipe::Logika))
            }
            "berkas_tulis" | "berkas_tambah" => {
                self.dorong(konteks, keluaran);
                let tipe_isi = self.kompilasi_ekspresi(&argumen[1], konteks, keluaran)?;
                if tipe_isi != Tipe::Teks {
                    return Err(galat(format!(
                        "isi berkas untuk '{}' harus teks, ditemukan {}",
                        nama,
                        tipe_isi.nama()
                    )));
                }
                let _ = writeln!(keluaran, "  mov %rax, %rsi");
                let _ = writeln!(keluaran, "  pop %rdi");
                konteks.tumpukan -= 1;
                let helper = if nama == "berkas_tulis" {
                    "__svara_berkas_tulis"
                } else {
                    "__svara_berkas_tambah"
                };
                let _ = writeln!(keluaran, "  call {}", helper);
                Ok(Some(Tipe::Logika))
            }
            _ => unreachable!("nama fungsi berkas sudah disaring"),
        }
    }

    /// Bangun daftar bilangan pada arena dengan layout `[panjang][elemen...]`.
    fn kompilasi_daftar(
        &mut self,
        isi: &[Ekspresi],
        konteks: &mut Konteks,
        keluaran: &mut String,
    ) -> Result<Tipe, Galat> {
        let mut tipe_elemen = None;
        for elemen in isi {
            let tipe = self.kompilasi_ekspresi(elemen, konteks, keluaran)?;
            if !matches!(tipe, Tipe::Bilangan | Tipe::Teks) {
                return Err(galat(format!(
                    "daftar natif hanya mendukung elemen bilangan atau teks, ditemukan {}",
                    tipe.nama()
                )));
            }
            match tipe_elemen {
                None => tipe_elemen = Some(tipe),
                Some(lama) if lama != tipe => {
                    return Err(galat(
                        "daftar natif harus homogen; semua elemen harus bilangan atau semua teks",
                    ));
                }
                Some(_) => {}
            }
            self.dorong(konteks, keluaran);
        }

        let padding = if konteks.tumpukan % 2 == 1 {
            let _ = writeln!(keluaran, "  sub $8, %rsp");
            konteks.tumpukan += 1;
            1
        } else {
            0
        };

        let ukuran = 8 * (isi.len() as i64 + 1);
        let _ = writeln!(keluaran, "  mov ${}, %rdi", ukuran);
        let _ = writeln!(keluaran, "  call __svara_alokasi");

        if padding == 1 {
            let _ = writeln!(keluaran, "  add $8, %rsp");
            konteks.tumpukan -= 1;
        }

        let _ = writeln!(keluaran, "  mov %rax, %r8");
        let _ = writeln!(keluaran, "  mov ${}, (%r8)", isi.len());
        for indeks in (1..=isi.len()).rev() {
            let _ = writeln!(keluaran, "  pop %rcx");
            let _ = writeln!(keluaran, "  mov %rcx, {}(%r8)", indeks * 8);
            konteks.tumpukan -= 1;
        }
        let _ = writeln!(keluaran, "  mov %r8, %rax");

        Ok(match tipe_elemen {
            Some(Tipe::Teks) => Tipe::DaftarTeks,
            _ => Tipe::Daftar,
        })
    }

    fn kompilasi_indeks(
        &mut self,
        objek: &Ekspresi,
        indeks: &Ekspresi,
        konteks: &mut Konteks,
        keluaran: &mut String,
    ) -> Result<Tipe, Galat> {
        if let Ekspresi::Teks(nama_bidang) = indeks {
            let tipe_objek = self.kompilasi_ekspresi(objek, konteks, keluaran)?;
            let nama_struktur = nama_struktur_dari(&tipe_objek)?;
            let (tipe_bidang, offset) = self.bidang_info(&nama_struktur, nama_bidang)?;
            let _ = writeln!(keluaran, "  add ${}, %rax", offset);
            self.emit_muat(&tipe_bidang, "(%rax)", keluaran);
            return Ok(tipe_bidang);
        }

        let tipe_objek = self.kompilasi_ekspresi(objek, konteks, keluaran)?;
        let elemen_array = match &tipe_objek {
            Tipe::Array(_, elemen) => Some((**elemen).clone()),
            Tipe::Penunjuk(dalam) => match dalam.as_ref() {
                Tipe::Array(_, elemen) => Some((**elemen).clone()),
                _ => None,
            },
            _ => None,
        };
        if let Some(elemen) = elemen_array {
            self.dorong(konteks, keluaran);
            let tipe_indeks = self.kompilasi_ekspresi(indeks, konteks, keluaran)?;
            if !matches!(tipe_indeks, Tipe::Bilangan | Tipe::U8) {
                return Err(galat(format!(
                    "indeks array harus bilangan, ditemukan {}",
                    tipe_indeks.nama()
                )));
            }
            self.tarik(konteks, keluaran);
            let _ = writeln!(keluaran, "  imul ${}, %rax", elemen.ukuran_elemen());
            let _ = writeln!(keluaran, "  add %rcx, %rax");
            self.emit_muat(&elemen, "(%rax)", keluaran);
            return Ok(elemen);
        }
        if !matches!(tipe_objek, Tipe::Daftar | Tipe::DaftarTeks | Tipe::Teks) {
            return Err(galat(format!(
                "indeks hanya mendukung daftar, teks, array, dan struct, ditemukan {}",
                tipe_objek.nama()
            )));
        }

        self.dorong(konteks, keluaran);
        let tipe_indeks = self.kompilasi_ekspresi(indeks, konteks, keluaran)?;
        if tipe_indeks != Tipe::Bilangan {
            return Err(galat(format!(
                "indeks harus bilangan, ditemukan {}",
                tipe_indeks.nama()
            )));
        }
        let _ = writeln!(keluaran, "  mov %rax, %rsi");
        let _ = writeln!(keluaran, "  pop %rdi");
        konteks.tumpukan -= 1;
        if tipe_objek == Tipe::Teks {
            let _ = writeln!(keluaran, "  call __svara_indeks_teks");
            return Ok(Tipe::Teks);
        }
        let _ = writeln!(keluaran, "  call __svara_alamat_indeks");
        let _ = writeln!(keluaran, "  mov (%rax), %rax");
        Ok(if tipe_objek == Tipe::DaftarTeks {
            Tipe::Teks
        } else {
            Tipe::Bilangan
        })
    }

    fn kompilasi_ubah_indeks(
        &mut self,
        objek: &Ekspresi,
        indeks: &Ekspresi,
        nilai: &Ekspresi,
        konteks: &mut Konteks,
        keluaran: &mut String,
    ) -> Result<(), Galat> {
        if let Ekspresi::Teks(nama_bidang) = indeks {
            let tipe_objek = self.kompilasi_ekspresi(objek, konteks, keluaran)?;
            let nama_struktur = nama_struktur_dari(&tipe_objek)?;
            let (tipe_bidang, offset) = self.bidang_info(&nama_struktur, nama_bidang)?;
            self.dorong(konteks, keluaran);
            let tipe_nilai =
                self.kompilasi_dengan_harapan(nilai, Some(&tipe_bidang), konteks, keluaran)?;
            if !cocok(&tipe_nilai, &tipe_bidang) {
                return Err(galat(format!(
                    "bidang '{}.{}' bertipe {}, tidak bisa diisi {}",
                    nama_struktur,
                    nama_bidang,
                    tipe_bidang.nama(),
                    tipe_nilai.nama()
                )));
            }
            self.tarik(konteks, keluaran);
            let _ = writeln!(keluaran, "  mov %rcx, %r8");
            self.emit_simpan(&tipe_bidang, &format!("{}(%r8)", offset), keluaran);
            return Ok(());
        }

        let tipe_objek = self.kompilasi_ekspresi(objek, konteks, keluaran)?;
        if let Tipe::Array(_, elemen) = &tipe_objek {
            let elemen = (**elemen).clone();
            self.dorong(konteks, keluaran);
            let tipe_indeks = self.kompilasi_ekspresi(indeks, konteks, keluaran)?;
            if !matches!(tipe_indeks, Tipe::Bilangan | Tipe::U8) {
                return Err(galat(format!(
                    "indeks array harus bilangan, ditemukan {}",
                    tipe_indeks.nama()
                )));
            }
            self.dorong(konteks, keluaran);
            let tipe_nilai =
                self.kompilasi_dengan_harapan(nilai, Some(&elemen), konteks, keluaran)?;
            if !cocok(&tipe_nilai, &elemen) {
                return Err(galat(format!(
                    "nilai yang disimpan ke array harus {}, ditemukan {}",
                    elemen.nama(),
                    tipe_nilai.nama()
                )));
            }
            let _ = writeln!(keluaran, "  mov %rax, %r8");
            self.tarik(konteks, keluaran);
            self.tarik(konteks, keluaran);
            let _ = writeln!(keluaran, "  imul ${}, %rcx", elemen.ukuran_elemen());
            let _ = writeln!(keluaran, "  add %rcx, %rsi");
            self.emit_simpan(&elemen, "(%rsi)", keluaran);
            let _ = writeln!(keluaran, "  mov %r8, %rax");
            return Ok(());
        }

        if let Tipe::Penunjuk(dalam) = &tipe_objek
            && let Tipe::Array(_, elemen) = dalam.as_ref()
        {
            let elemen = (**elemen).clone();
            self.dorong(konteks, keluaran);
            let tipe_indeks = self.kompilasi_indeks_sederhana(indeks, konteks, keluaran)?;
            let _ = tipe_indeks;
            self.dorong(konteks, keluaran);
            let tipe_nilai =
                self.kompilasi_dengan_harapan(nilai, Some(&elemen), konteks, keluaran)?;
            if !cocok(&tipe_nilai, &elemen) {
                return Err(galat(format!(
                    "nilai yang disimpan ke array harus {}, ditemukan {}",
                    elemen.nama(),
                    tipe_nilai.nama()
                )));
            }
            let _ = writeln!(keluaran, "  mov %rax, %r8");
            self.tarik(konteks, keluaran);
            self.tarik(konteks, keluaran);
            let _ = writeln!(keluaran, "  imul ${}, %rcx", elemen.ukuran_elemen());
            let _ = writeln!(keluaran, "  add %rcx, %rsi");
            self.emit_simpan(&elemen, "(%rsi)", keluaran);
            let _ = writeln!(keluaran, "  mov %r8, %rax");
            return Ok(());
        }

        let tipe_elemen = match tipe_objek {
            Tipe::Daftar => Tipe::Bilangan,
            Tipe::DaftarTeks => Tipe::Teks,
            lain => {
                return Err(galat(format!(
                    "penugasan indeks hanya mendukung daftar dan array, ditemukan {}",
                    lain.nama()
                )));
            }
        };
        self.dorong(konteks, keluaran);

        let tipe_indeks = self.kompilasi_ekspresi(indeks, konteks, keluaran)?;
        if tipe_indeks != Tipe::Bilangan {
            return Err(galat(format!(
                "indeks daftar harus bilangan, ditemukan {}",
                tipe_indeks.nama()
            )));
        }
        self.dorong(konteks, keluaran);

        let tipe_nilai = self.kompilasi_ekspresi(nilai, konteks, keluaran)?;
        if tipe_nilai != tipe_elemen {
            return Err(galat(format!(
                "nilai yang disimpan ke daftar harus {}, ditemukan {}",
                tipe_elemen.nama(),
                tipe_nilai.nama()
            )));
        }

        let _ = writeln!(keluaran, "  mov %rax, %r8");
        let _ = writeln!(keluaran, "  pop %rsi");
        let _ = writeln!(keluaran, "  pop %rdi");
        konteks.tumpukan -= 2;
        let _ = writeln!(keluaran, "  call __svara_alamat_indeks");
        let _ = writeln!(keluaran, "  mov %r8, (%rax)");
        Ok(())
    }

    fn kompilasi_indeks_sederhana(
        &mut self,
        indeks: &Ekspresi,
        konteks: &mut Konteks,
        keluaran: &mut String,
    ) -> Result<Tipe, Galat> {
        let tipe = self.kompilasi_ekspresi(indeks, konteks, keluaran)?;
        if !matches!(tipe, Tipe::Bilangan | Tipe::U8) {
            return Err(galat(format!(
                "indeks array harus bilangan, ditemukan {}",
                tipe.nama()
            )));
        }
        Ok(tipe)
    }

    /// Iterasi `untuk ... dalam daftar` dengan snapshot, agar mutasi daftar di
    /// dalam badan perulangan tidak memengaruhi urutan iterasi (sama seperti
    /// interpreter).
    fn kompilasi_untuk_daftar(
        &mut self,
        nama: &str,
        nama_indeks: Option<&str>,
        iterable: &Ekspresi,
        blok: &[Pernyataan],
        konteks: &mut Konteks,
        keluaran: &mut String,
    ) -> Result<(), Galat> {
        konteks.lingkup.push(HashSet::new());

        let slot_daftar = konteks.ambil_slot();
        let slot_panjang = konteks.ambil_slot();
        let slot_indeks = konteks.ambil_slot();

        let tipe = self.kompilasi_ekspresi(iterable, konteks, keluaran)?;

        // Teks diiterasi per karakter, sama seperti interpreter. Setiap
        // karakter dibuat sebagai teks baru di arena.
        if tipe == Tipe::Teks {
            let _ = writeln!(keluaran, "  mov %rax, {}(%rbp)", alamat_slot(slot_daftar));
            let _ = writeln!(keluaran, "  call __svara_panjang_teks");
            let _ = writeln!(keluaran, "  mov %rax, {}(%rbp)", alamat_slot(slot_panjang));
            let _ = writeln!(keluaran, "  mov $0, %rax");
            let _ = writeln!(keluaran, "  mov %rax, {}(%rbp)", alamat_slot(slot_indeks));

            konteks.deklarasikan(nama, Tipe::Teks)?;
            let slot_nilai = konteks
                .cari_slot(nama)
                .expect("variabel perulangan baru saja dideklarasikan")
                .indeks;
            let slot_indeks_terlihat = match nama_indeks {
                Some(nama_indeks) => {
                    konteks.deklarasikan(nama_indeks, Tipe::Bilangan)?;
                    Some(
                        konteks
                            .cari_slot(nama_indeks)
                            .expect("variabel indeks baru saja dideklarasikan")
                            .indeks,
                    )
                }
                None => None,
            };

            let label_mulai = self.label_baru("teks");
            let label_langkah = self.label_baru("teks_langkah");
            let label_akhir = self.label_baru("teks_akhir");

            let _ = writeln!(keluaran, "{}:", label_mulai);
            let _ = writeln!(keluaran, "  mov {}(%rbp), %rax", alamat_slot(slot_indeks));
            let _ = writeln!(keluaran, "  mov {}(%rbp), %rcx", alamat_slot(slot_panjang));
            let _ = writeln!(keluaran, "  cmp %rcx, %rax");
            let _ = writeln!(keluaran, "  jge {}", label_akhir);
            if let Some(slot_indeks_terlihat) = slot_indeks_terlihat {
                let _ = writeln!(
                    keluaran,
                    "  mov %rax, {}(%rbp)",
                    alamat_slot(slot_indeks_terlihat)
                );
            }
            let _ = writeln!(keluaran, "  mov {}(%rbp), %rdi", alamat_slot(slot_daftar));
            let _ = writeln!(keluaran, "  mov {}(%rbp), %rsi", alamat_slot(slot_indeks));
            let _ = writeln!(keluaran, "  call __svara_indeks_teks");
            let _ = writeln!(keluaran, "  mov %rax, {}(%rbp)", alamat_slot(slot_nilai));

            konteks
                .perulangan
                .push((label_langkah.clone(), label_akhir.clone()));
            self.kompilasi_blok(blok, konteks, keluaran, true)?;
            konteks.perulangan.pop();

            let _ = writeln!(keluaran, "{}:", label_langkah);
            let _ = writeln!(keluaran, "  mov {}(%rbp), %rax", alamat_slot(slot_indeks));
            let _ = writeln!(keluaran, "  inc %rax");
            let _ = writeln!(keluaran, "  mov %rax, {}(%rbp)", alamat_slot(slot_indeks));
            let _ = writeln!(keluaran, "  jmp {}", label_mulai);
            let _ = writeln!(keluaran, "{}:", label_akhir);

            konteks.tutup_lingkup();
            return Ok(());
        }

        let tipe_elemen = match tipe {
            Tipe::Daftar => Tipe::Bilangan,
            Tipe::DaftarTeks => Tipe::Teks,
            lain => {
                return Err(galat(format!(
                    "'untuk ... dalam' natif hanya mendukung rentang, teks, atau daftar, ditemukan {}",
                    lain.nama()
                )));
            }
        };
        let _ = writeln!(keluaran, "  mov %rax, {}(%rbp)", alamat_slot(slot_daftar));

        let _ = writeln!(keluaran, "  mov (%rax), %rcx");
        let _ = writeln!(keluaran, "  mov %rcx, {}(%rbp)", alamat_slot(slot_panjang));
        let _ = writeln!(keluaran, "  lea 8(,%rcx,8), %rdi");
        let _ = writeln!(keluaran, "  call __svara_alokasi");
        let _ = writeln!(keluaran, "  mov %rax, %rdi");
        let _ = writeln!(keluaran, "  mov {}(%rbp), %rsi", alamat_slot(slot_daftar));
        let _ = writeln!(keluaran, "  mov {}(%rbp), %rcx", alamat_slot(slot_panjang));
        let _ = writeln!(keluaran, "  inc %rcx");
        let _ = writeln!(keluaran, "  rep movsq");
        let _ = writeln!(keluaran, "  mov %rax, {}(%rbp)", alamat_slot(slot_daftar));

        let _ = writeln!(keluaran, "  mov $0, %rax");
        let _ = writeln!(keluaran, "  mov %rax, {}(%rbp)", alamat_slot(slot_indeks));

        konteks.deklarasikan(nama, tipe_elemen)?;
        let slot_nilai = konteks
            .cari_slot(nama)
            .expect("variabel perulangan baru saja dideklarasikan")
            .indeks;

        let slot_indeks_terlihat = match nama_indeks {
            Some(nama_indeks) => {
                konteks.deklarasikan(nama_indeks, Tipe::Bilangan)?;
                Some(
                    konteks
                        .cari_slot(nama_indeks)
                        .expect("variabel indeks baru saja dideklarasikan")
                        .indeks,
                )
            }
            None => None,
        };

        let label_mulai = self.label_baru("daftar");
        let label_langkah = self.label_baru("daftar_langkah");
        let label_akhir = self.label_baru("daftar_akhir");

        let _ = writeln!(keluaran, "{}:", label_mulai);
        let _ = writeln!(keluaran, "  mov {}(%rbp), %rax", alamat_slot(slot_indeks));
        let _ = writeln!(keluaran, "  mov {}(%rbp), %rcx", alamat_slot(slot_daftar));
        let _ = writeln!(keluaran, "  cmp (%rcx), %rax");
        let _ = writeln!(keluaran, "  jge {}", label_akhir);
        let _ = writeln!(keluaran, "  mov 8(%rcx,%rax,8), %rdx");
        let _ = writeln!(keluaran, "  mov %rdx, {}(%rbp)", alamat_slot(slot_nilai));
        if let Some(slot_indeks_terlihat) = slot_indeks_terlihat {
            let _ = writeln!(
                keluaran,
                "  mov %rax, {}(%rbp)",
                alamat_slot(slot_indeks_terlihat)
            );
        }

        konteks
            .perulangan
            .push((label_langkah.clone(), label_akhir.clone()));
        self.kompilasi_blok(blok, konteks, keluaran, true)?;
        konteks.perulangan.pop();

        let _ = writeln!(keluaran, "{}:", label_langkah);
        let _ = writeln!(keluaran, "  mov {}(%rbp), %rax", alamat_slot(slot_indeks));
        let _ = writeln!(keluaran, "  inc %rax");
        let _ = writeln!(keluaran, "  mov %rax, {}(%rbp)", alamat_slot(slot_indeks));
        let _ = writeln!(keluaran, "  jmp {}", label_mulai);
        let _ = writeln!(keluaran, "{}:", label_akhir);

        konteks.tutup_lingkup();
        Ok(())
    }

    fn tulis_tetap(&self, keluaran: &mut String, label: &str, panjang: usize) {
        let _ = writeln!(keluaran, "  lea {}(%rip), %rsi", label);
        let _ = writeln!(keluaran, "  mov ${}, %edx", panjang);
        let _ = writeln!(keluaran, "  call __svara_tulis");
    }

    fn dorong(&self, konteks: &mut Konteks, keluaran: &mut String) {
        let _ = writeln!(keluaran, "  push %rax");
        konteks.tumpukan += 1;
    }

    fn tarik(&self, konteks: &mut Konteks, keluaran: &mut String) {
        let _ = writeln!(keluaran, "  pop %rcx");
        konteks.tumpukan -= 1;
    }

    fn emit_titik_masuk(&mut self) {
        let entri = if self.ada_utama {
            "__svara_fn_utama"
        } else {
            "__svara_utama"
        };

        let _ = writeln!(self.teks, ".global _start");
        let _ = writeln!(self.teks, "_start:");
        let _ = writeln!(self.teks, "  mov (%rsp), %rax");
        let _ = writeln!(self.teks, "  mov %rax, __svara_argc(%rip)");
        let _ = writeln!(self.teks, "  lea 8(%rsp), %rax");
        let _ = writeln!(self.teks, "  mov %rax, __svara_argv(%rip)");
        if self.ada_utama && !self.global_urut.is_empty() {
            let _ = writeln!(self.teks, "  call __svara_init_global");
        }
        let _ = writeln!(self.teks, "  call {}", entri);
        let _ = writeln!(self.teks, "  mov %rax, %rdi");
        let _ = writeln!(self.teks, "  mov $60, %rax");
        let _ = writeln!(self.teks, "  syscall");
    }

    fn emit_global(&mut self) {
        let _ = writeln!(self.bss, "  .section .bss");
        let _ = writeln!(self.bss, "  .align 8");
        let _ = writeln!(self.bss, "__svara_argc:");
        let _ = writeln!(self.bss, "  .zero 8");
        let _ = writeln!(self.bss, "__svara_argv:");
        let _ = writeln!(self.bss, "  .zero 8");
        for nama in &self.global_urut {
            let global = self
                .global
                .get(nama)
                .expect("setiap global yang diurutkan sudah terdaftar");
            let _ = writeln!(self.bss, "  .align 8");
            let _ = writeln!(self.bss, "{}:", global.label);
            let _ = writeln!(self.bss, "  .zero 8");
        }
    }

    fn emit_runtime(&mut self) {
        const PESAN_NOL: &str = "Galat Runtime: pembagian dengan nol\n";
        const PESAN_LANGKAH: &str = "Galat Runtime: langkah 'rentang' tidak boleh nol\n";
        const PESAN_ARENA: &str = "Galat Runtime: arena teks habis\n";
        const PESAN_INDEKS: &str = "Galat Runtime: indeks daftar di luar batas\n";
        const PESAN_BERKAS_BACA: &str = "Galat Runtime: gagal membaca berkas\n";
        const PESAN_BERKAS_TULIS: &str = "Galat Runtime: gagal menulis berkas\n";
        const PESAN_POTONG: &str = "Galat Runtime: posisi potong di luar batas\n";
        const PESAN_INDEKS_TEKS: &str = "Galat Runtime: indeks teks di luar batas\n";
        const PESAN_KARAKTER: &str = "Galat Runtime: kode karakter di luar jangkauan Unicode\n";

        let runtime = r#"
__svara_tulis:
  mov $1, %rax
  mov $1, %rdi
  syscall
  ret

__svara_panjang_teks:
  mov (%rax), %rcx
  lea 8(%rax), %rsi
  xor %eax, %eax
.Lsvara_panjang_loop:
  test %rcx, %rcx
  jz .Lsvara_panjang_selesai
  movzbl (%rsi), %edx
  and $0xC0, %dl
  cmp $0x80, %dl
  je .Lsvara_panjang_lanjut
  inc %rax
.Lsvara_panjang_lanjut:
  inc %rsi
  dec %rcx
  jmp .Lsvara_panjang_loop
.Lsvara_panjang_selesai:
  ret

# Daftar bilangan: [panjang][elemen i64...]. Masukan: %rdi = daftar,
# %rsi = indeks. Keluaran: %rax = alamat elemen. Indeks negatif dihitung
# dari akhir, sama seperti interpreter.
__svara_alamat_indeks:
  mov (%rdi), %rcx
  test %rsi, %rsi
  jns .Lsvara_indeks_cek
  add %rcx, %rsi
.Lsvara_indeks_cek:
  test %rsi, %rsi
  js .Lsvara_indeks_galat
  cmp %rcx, %rsi
  jge .Lsvara_indeks_galat
  lea 8(%rdi,%rsi,8), %rax
  ret
.Lsvara_indeks_galat:
  lea __svara_pesan_indeks(%rip), %rsi
  mov $PESAN_INDEKS_PANJANG, %edx
  mov $1, %rax
  mov $2, %rdi
  syscall
  mov $60, %rax
  mov $1, %rdi
  syscall

# Hitung offset byte untuk karakter ke-k. Masukan: %rdi = data byte,
# %rcx = panjang byte, %rsi = indeks karakter. Keluaran: %rax = offset byte.
__svara_karakter_ke_byte:
  xor %eax, %eax
  test %rsi, %rsi
  jz .Lsvara_karakter_selesai
.Lsvara_karakter_loop:
  cmp %rcx, %rax
  jae .Lsvara_karakter_selesai
  inc %rax
.Lsvara_karakter_gabung:
  cmp %rcx, %rax
  jae .Lsvara_karakter_lanjut
  movzbl (%rdi,%rax), %edx
  and $0xC0, %edx
  cmp $0x80, %edx
  jne .Lsvara_karakter_lanjut
  inc %rax
  jmp .Lsvara_karakter_gabung
.Lsvara_karakter_lanjut:
  dec %rsi
  jnz .Lsvara_karakter_loop
.Lsvara_karakter_selesai:
  ret

# Potong teks berbasis karakter. Masukan: %rdi = teks, %rsi = mulai,
# %rdx = akhir. Keluaran: %rax = teks baru.
__svara_potong_teks:
  push %rbp
  mov %rsp, %rbp
  push %rbx
  push %r12
  push %r13
  push %r14
  mov %rdi, %rbx
  mov %rdx, %r12
  mov %rsi, %r14
  mov %rbx, %rax
  call __svara_panjang_teks
  mov %rax, %r13
  test %r14, %r14
  jns .Lsvara_potong_teks_mulai_ok
  add %r13, %r14
.Lsvara_potong_teks_mulai_ok:
  test %r14, %r14
  js .Lsvara_potong_galat
  cmp %r13, %r14
  jg .Lsvara_potong_galat
  test %r12, %r12
  jns .Lsvara_potong_teks_akhir_ok
  add %r13, %r12
.Lsvara_potong_teks_akhir_ok:
  test %r12, %r12
  js .Lsvara_potong_galat
  cmp %r13, %r12
  jg .Lsvara_potong_galat
  cmp %r14, %r12
  jl .Lsvara_potong_galat
  lea 8(%rbx), %rdi
  mov (%rbx), %rcx
  mov %r14, %rsi
  call __svara_karakter_ke_byte
  mov %rax, %r14
  lea 8(%rbx), %rdi
  mov (%rbx), %rcx
  mov %r12, %rsi
  call __svara_karakter_ke_byte
  mov %rax, %r12
  sub %r14, %r12
  lea 8(%r12), %rdi
  call __svara_alokasi
  mov %rax, %r13
  mov %r12, (%r13)
  lea 8(%r13), %rdi
  lea 8(%rbx,%r14), %rsi
  mov %r12, %rcx
  rep movsb
  mov %r13, %rax
  pop %r14
  pop %r13
  pop %r12
  pop %rbx
  leave
  ret

# Potong daftar bilangan. Masukan: %rdi = daftar, %rsi = mulai,
# %rdx = akhir. Keluaran: %rax = daftar baru.
__svara_potong_daftar:
  push %rbp
  mov %rsp, %rbp
  push %rbx
  push %r12
  push %r13
  push %r14
  mov %rdi, %rbx
  mov (%rbx), %r13
  mov %rsi, %r14
  mov %rdx, %r12
  test %r14, %r14
  jns .Lsvara_potong_daftar_mulai_ok
  add %r13, %r14
.Lsvara_potong_daftar_mulai_ok:
  test %r14, %r14
  js .Lsvara_potong_galat
  cmp %r13, %r14
  jg .Lsvara_potong_galat
  test %r12, %r12
  jns .Lsvara_potong_daftar_akhir_ok
  add %r13, %r12
.Lsvara_potong_daftar_akhir_ok:
  test %r12, %r12
  js .Lsvara_potong_galat
  cmp %r13, %r12
  jg .Lsvara_potong_galat
  cmp %r14, %r12
  jl .Lsvara_potong_galat
  sub %r14, %r12
  lea 8(,%r12,8), %rdi
  call __svara_alokasi
  mov %rax, %r13
  mov %r12, (%r13)
  lea 8(%r13), %rdi
  lea 8(%rbx,%r14,8), %rsi
  mov %r12, %rcx
  rep movsq
  mov %r13, %rax
  pop %r14
  pop %r13
  pop %r12
  pop %rbx
  leave
  ret

.Lsvara_potong_galat:
  lea __svara_pesan_potong(%rip), %rsi
  mov $PESAN_POTONG_PANJANG, %edx
  mov $1, %rax
  mov $2, %rdi
  syscall
  mov $60, %rax
  mov $1, %rdi
  syscall

# Indeks teks berbasis karakter. Masukan: %rdi = teks, %rsi = indeks.
# Keluaran: %rax = teks satu karakter.
__svara_indeks_teks:
  push %rbp
  mov %rsp, %rbp
  push %rbx
  push %r12
  push %r13
  push %r14
  mov %rdi, %rbx
  mov %rsi, %r14
  mov %rbx, %rax
  call __svara_panjang_teks
  mov %rax, %r13
  test %r14, %r14
  jns .Lsvara_indeks_teks_cek
  add %r13, %r14
.Lsvara_indeks_teks_cek:
  test %r14, %r14
  js .Lsvara_indeks_teks_galat
  cmp %r13, %r14
  jge .Lsvara_indeks_teks_galat
  lea 8(%rbx), %rdi
  mov (%rbx), %rcx
  mov %r14, %rsi
  call __svara_karakter_ke_byte
  mov %rax, %r14
  lea 8(%rbx,%r14), %rsi
  movzbl (%rsi), %eax
  mov $1, %r12
  cmp $0x80, %eax
  jb .Lsvara_indeks_teks_ukuran
  mov $2, %r12
  cmp $0xE0, %eax
  jb .Lsvara_indeks_teks_ukuran
  mov $3, %r12
  cmp $0xF0, %eax
  jb .Lsvara_indeks_teks_ukuran
  mov $4, %r12
.Lsvara_indeks_teks_ukuran:
  lea 8(%r12), %rdi
  call __svara_alokasi
  mov %rax, %r13
  mov %r12, (%r13)
  lea 8(%r13), %rdi
  lea 8(%rbx,%r14), %rsi
  mov %r12, %rcx
  rep movsb
  mov %r13, %rax
  pop %r14
  pop %r13
  pop %r12
  pop %rbx
  leave
  ret
.Lsvara_indeks_teks_galat:
  lea __svara_pesan_indeks_teks(%rip), %rsi
  mov $PESAN_INDEKS_TEKS_PANJANG, %edx
  mov $1, %rax
  mov $2, %rdi
  syscall
  mov $60, %rax
  mov $1, %rdi
  syscall

# Kode titik Unicode karakter pertama. Masukan: %rdi = teks.
# Keluaran: %rax = kode, atau -1 bila teks kosong.
__svara_kode_karakter:
  mov (%rdi), %rcx
  test %rcx, %rcx
  jz .Lsvara_kode_kosong
  lea 8(%rdi), %rsi
  movzbl (%rsi), %eax
  cmp $0x80, %eax
  jb .Lsvara_kode_selesai
  cmp $0xE0, %eax
  jb .Lsvara_kode_dua
  cmp $0xF0, %eax
  jb .Lsvara_kode_tiga
  and $0x07, %eax
  shl $18, %eax
  movzbl 1(%rsi), %edx
  and $0x3F, %edx
  shl $12, %edx
  or %edx, %eax
  movzbl 2(%rsi), %edx
  and $0x3F, %edx
  shl $6, %edx
  or %edx, %eax
  movzbl 3(%rsi), %edx
  and $0x3F, %edx
  or %edx, %eax
  ret
.Lsvara_kode_dua:
  and $0x1F, %eax
  shl $6, %eax
  movzbl 1(%rsi), %edx
  and $0x3F, %edx
  or %edx, %eax
  ret
.Lsvara_kode_tiga:
  and $0x0F, %eax
  shl $12, %eax
  movzbl 1(%rsi), %edx
  and $0x3F, %edx
  shl $6, %edx
  or %edx, %eax
  movzbl 2(%rsi), %edx
  and $0x3F, %edx
  or %edx, %eax
  ret
.Lsvara_kode_kosong:
  mov $-1, %rax
.Lsvara_kode_selesai:
  ret

# Teks satu karakter dari kode Unicode. Masukan: %rdi = kode.
# Keluaran: %rax = teks.
__svara_karakter_dari_kode:
  push %rbp
  mov %rsp, %rbp
  push %rbx
  push %r12
  push %r13
  mov %rdi, %rbx
  test %rbx, %rbx
  js .Lsvara_dari_kode_galat
  cmp $0x110000, %rbx
  jae .Lsvara_dari_kode_galat
  cmp $0xD800, %rbx
  jb .Lsvara_dari_kode_ukuran
  cmp $0xE000, %rbx
  jb .Lsvara_dari_kode_galat
.Lsvara_dari_kode_ukuran:
  mov $1, %r12
  cmp $0x80, %rbx
  jb .Lsvara_dari_kode_siap
  mov $2, %r12
  cmp $0x800, %rbx
  jb .Lsvara_dari_kode_siap
  mov $3, %r12
  cmp $0x10000, %rbx
  jb .Lsvara_dari_kode_siap
  mov $4, %r12
.Lsvara_dari_kode_siap:
  lea 8(%r12), %rdi
  call __svara_alokasi
  mov %rax, %r13
  mov %r12, (%r13)
  lea 8(%r13), %rdi
  cmp $1, %r12
  je .Lsvara_dari_kode_satu
  cmp $2, %r12
  je .Lsvara_dari_kode_dua
  cmp $3, %r12
  je .Lsvara_dari_kode_tiga
  mov %rbx, %rcx
  shr $18, %rcx
  or $0xF0, %cl
  mov %cl, (%rdi)
  mov %rbx, %rcx
  shr $12, %rcx
  and $0x3F, %cl
  or $0x80, %cl
  mov %cl, 1(%rdi)
  mov %rbx, %rcx
  shr $6, %rcx
  and $0x3F, %cl
  or $0x80, %cl
  mov %cl, 2(%rdi)
  mov %rbx, %rcx
  and $0x3F, %cl
  or $0x80, %cl
  mov %cl, 3(%rdi)
  jmp .Lsvara_dari_kode_selesai
.Lsvara_dari_kode_satu:
  mov %bl, (%rdi)
  jmp .Lsvara_dari_kode_selesai
.Lsvara_dari_kode_dua:
  mov %rbx, %rcx
  shr $6, %rcx
  or $0xC0, %cl
  mov %cl, (%rdi)
  mov %rbx, %rcx
  and $0x3F, %cl
  or $0x80, %cl
  mov %cl, 1(%rdi)
  jmp .Lsvara_dari_kode_selesai
.Lsvara_dari_kode_tiga:
  mov %rbx, %rcx
  shr $12, %rcx
  or $0xE0, %cl
  mov %cl, (%rdi)
  mov %rbx, %rcx
  shr $6, %rcx
  and $0x3F, %cl
  or $0x80, %cl
  mov %cl, 1(%rdi)
  mov %rbx, %rcx
  and $0x3F, %cl
  or $0x80, %cl
  mov %cl, 2(%rdi)
  jmp .Lsvara_dari_kode_selesai
.Lsvara_dari_kode_selesai:
  mov %r13, %rax
  pop %r13
  pop %r12
  pop %rbx
  leave
  ret
.Lsvara_dari_kode_galat:
  lea __svara_pesan_karakter(%rip), %rsi
  mov $PESAN_KARAKTER_PANJANG, %edx
  mov $1, %rax
  mov $2, %rdi
  syscall
  mov $60, %rax
  mov $1, %rdi
  syscall

# Salin teks jalur menjadi string NUL-terminated di arena.
# Masukan: %rax = teks. Keluaran: %rax = salinan NUL-terminated.
__svara_jalur_salin:
  push %rbp
  mov %rsp, %rbp
  push %rbx
  push %r12
  push %r13
  push %r14
  mov %rax, %rbx
  mov (%rbx), %r12
  lea 1(%r12), %rdi
  call __svara_alokasi
  mov %rax, %r13
  mov %rax, %rdi
  lea 8(%rbx), %rsi
  mov %r12, %rcx
  rep movsb
  movb $0, (%rdi)
  mov %r13, %rax
  pop %r14
  pop %r13
  pop %r12
  pop %rbx
  leave
  ret

# Baca berkas menjadi teks [panjang][byte]. Masukan: %rax = jalur.
__svara_berkas_baca:
  push %rbp
  mov %rsp, %rbp
  push %rbx
  push %r12
  push %r13
  push %r14
  call __svara_jalur_salin
  mov %rax, %rdi
  xor %esi, %esi
  xor %edx, %edx
  mov $2, %rax
  syscall
  test %rax, %rax
  js .Lsvara_berkas_baca_gagal
  mov %rax, %rbx
  mov %rbx, %rdi
  xor %esi, %esi
  mov $2, %edx
  mov $8, %rax
  syscall
  test %rax, %rax
  js .Lsvara_berkas_baca_tutup_gagal
  mov %rax, %r12
  mov %rbx, %rdi
  xor %esi, %esi
  xor %edx, %edx
  mov $8, %rax
  syscall
  lea 8(%r12), %rdi
  call __svara_alokasi
  mov %rax, %r13
  mov %r12, (%r13)
  xor %r14d, %r14d
.Lsvara_berkas_baca_loop:
  cmp %r12, %r14
  jae .Lsvara_berkas_baca_selesai
  mov %rbx, %rdi
  lea 8(%r13,%r14), %rsi
  mov %r12, %rdx
  sub %r14, %rdx
  xor %eax, %eax
  syscall
  test %rax, %rax
  js .Lsvara_berkas_baca_tutup_gagal
  jz .Lsvara_berkas_baca_pendek
  add %rax, %r14
  jmp .Lsvara_berkas_baca_loop
.Lsvara_berkas_baca_pendek:
  mov %r14, (%r13)
.Lsvara_berkas_baca_selesai:
  mov %rbx, %rdi
  mov $3, %rax
  syscall
  mov %r13, %rax
  pop %r14
  pop %r13
  pop %r12
  pop %rbx
  leave
  ret
.Lsvara_berkas_baca_tutup_gagal:
  mov %rbx, %rdi
  mov $3, %rax
  syscall
.Lsvara_berkas_baca_gagal:
  lea __svara_pesan_berkas_baca(%rip), %rsi
  mov $PESAN_BERKAS_BACA_PANJANG, %edx
  mov $1, %rax
  mov $2, %rdi
  syscall
  mov $60, %rax
  mov $1, %rdi
  syscall

# Cek keberadaan berkas. Masukan: %rax = jalur. Keluaran: %rax = 0/1.
__svara_berkas_ada:
  push %rbp
  mov %rsp, %rbp
  push %rbx
  push %r12
  push %r13
  push %r14
  call __svara_jalur_salin
  mov %rax, %rdi
  xor %esi, %esi
  xor %edx, %edx
  mov $2, %rax
  syscall
  test %rax, %rax
  js .Lsvara_berkas_tidak_ada
  mov %rax, %rdi
  mov $3, %rax
  syscall
  mov $1, %rax
  jmp .Lsvara_berkas_ada_selesai
.Lsvara_berkas_tidak_ada:
  xor %eax, %eax
.Lsvara_berkas_ada_selesai:
  pop %r14
  pop %r13
  pop %r12
  pop %rbx
  leave
  ret

__svara_berkas_tulis:
  mov $577, %r8d
  jmp __svara_berkas_tulis_umum

__svara_berkas_tambah:
  mov $1089, %r8d

# Tulis seluruh isi teks ke berkas. Masukan: %rdi = jalur, %rsi = isi.
__svara_berkas_tulis_umum:
  push %rbp
  mov %rsp, %rbp
  push %rbx
  push %r12
  push %r13
  push %r14
  mov %rsi, %r12
  mov %r8, %r14
  mov %rdi, %rax
  call __svara_jalur_salin
  mov %rax, %rdi
  mov %r14, %rsi
  mov $420, %rdx
  mov $2, %rax
  syscall
  test %rax, %rax
  js .Lsvara_berkas_tulis_gagal
  mov %rax, %rbx
  mov (%r12), %r13
  lea 8(%r12), %r14
.Lsvara_berkas_tulis_loop:
  test %r13, %r13
  jz .Lsvara_berkas_tulis_selesai
  mov %rbx, %rdi
  mov %r14, %rsi
  mov %r13, %rdx
  mov $1, %rax
  syscall
  test %rax, %rax
  jle .Lsvara_berkas_tulis_tutup_gagal
  add %rax, %r14
  sub %rax, %r13
  jmp .Lsvara_berkas_tulis_loop
.Lsvara_berkas_tulis_selesai:
  mov %rbx, %rdi
  mov $3, %rax
  syscall
  mov $1, %rax
  pop %r14
  pop %r13
  pop %r12
  pop %rbx
  leave
  ret
.Lsvara_berkas_tulis_tutup_gagal:
  mov %rbx, %rdi
  mov $3, %rax
  syscall
.Lsvara_berkas_tulis_gagal:
  lea __svara_pesan_berkas_tulis(%rip), %rsi
  mov $PESAN_BERKAS_TULIS_PANJANG, %edx
  mov $1, %rax
  mov $2, %rdi
  syscall
  mov $60, %rax
  mov $1, %rdi
  syscall

__svara_cetak_daftar:
  push %rbp
  mov %rsp, %rbp
  push %rbx
  push %r12
  push %r13
  push %r14
  mov %rax, %rbx
  mov (%rbx), %r12
  lea __svara_buka_daftar(%rip), %rsi
  mov $1, %edx
  call __svara_tulis
  xor %r13d, %r13d
.Lsvara_daftar_loop:
  cmp %r12, %r13
  jae .Lsvara_daftar_tutup
  test %r13, %r13
  jz .Lsvara_daftar_elemen
  lea __svara_pemisah_daftar(%rip), %rsi
  mov $2, %edx
  call __svara_tulis
.Lsvara_daftar_elemen:
  mov 8(%rbx,%r13,8), %rax
  call __svara_cetak_bilangan
  inc %r13
  jmp .Lsvara_daftar_loop
.Lsvara_daftar_tutup:
  lea __svara_tutup_daftar(%rip), %rsi
  mov $1, %edx
  call __svara_tulis
  pop %r14
  pop %r13
  pop %r12
  pop %rbx
  leave
  ret

__svara_cetak_daftar_teks:
  push %rbp
  mov %rsp, %rbp
  push %rbx
  push %r12
  push %r13
  push %r14
  mov %rax, %rbx
  mov (%rbx), %r12
  lea __svara_buka_daftar(%rip), %rsi
  mov $1, %edx
  call __svara_tulis
  xor %r13d, %r13d
.Lsvara_daftar_teks_loop:
  cmp %r12, %r13
  jae .Lsvara_daftar_teks_tutup
  test %r13, %r13
  jz .Lsvara_daftar_teks_elemen
  lea __svara_pemisah_daftar(%rip), %rsi
  mov $2, %edx
  call __svara_tulis
.Lsvara_daftar_teks_elemen:
  lea __svara_petik(%rip), %rsi
  mov $1, %edx
  call __svara_tulis
  mov 8(%rbx,%r13,8), %rsi
  mov (%rsi), %rdx
  add $8, %rsi
  call __svara_tulis
  lea __svara_petik(%rip), %rsi
  mov $1, %edx
  call __svara_tulis
  inc %r13
  jmp .Lsvara_daftar_teks_loop
.Lsvara_daftar_teks_tutup:
  lea __svara_tutup_daftar(%rip), %rsi
  mov $1, %edx
  call __svara_tulis
  pop %r14
  pop %r13
  pop %r12
  pop %rbx
  leave
  ret

# Gabungkan daftar teks dengan pemisah. Masukan: %rdi = daftar teks,
# %rsi = teks pemisah. Keluaran: %rax = teks baru di arena.
__svara_gabung_daftar_teks:
  push %rbp
  mov %rsp, %rbp
  push %rbx
  push %r12
  push %r13
  push %r14
  push %r15
  sub $8, %rsp
  mov %rdi, %rbx
  mov %rsi, %r13
  mov (%rbx), %r12
  mov (%r13), %r14
  xor %r15d, %r15d
  xor %ecx, %ecx
.Lsvara_gabung_hitung:
  cmp %r12, %rcx
  jge .Lsvara_gabung_hitung_selesai
  mov 8(%rbx,%rcx,8), %rax
  add (%rax), %r15
  inc %rcx
  jmp .Lsvara_gabung_hitung
.Lsvara_gabung_hitung_selesai:
  test %r12, %r12
  jz .Lsvara_gabung_alokasi
  mov %r12, %rax
  dec %rax
  imul %r14, %rax
  add %rax, %r15
.Lsvara_gabung_alokasi:
  lea 8(%r15), %rdi
  call __svara_alokasi
  mov %rax, (%rsp)
  mov %r15, (%rax)
  lea 8(%rax), %rdi
  xor %r15d, %r15d
.Lsvara_gabung_salin:
  cmp %r12, %r15
  jge .Lsvara_gabung_selesai
  test %r15, %r15
  jz .Lsvara_gabung_elemen
  mov %r13, %rsi
  add $8, %rsi
  mov %r14, %rcx
  rep movsb
.Lsvara_gabung_elemen:
  mov 8(%rbx,%r15,8), %rsi
  mov (%rsi), %rcx
  add $8, %rsi
  rep movsb
  inc %r15
  jmp .Lsvara_gabung_salin
.Lsvara_gabung_selesai:
  mov (%rsp), %rax
  add $8, %rsp
  pop %r15
  pop %r14
  pop %r13
  pop %r12
  pop %rbx
  leave
  ret

# Apakah teks %rdi diawali teks %rsi? Keluaran: %rax 0/1.
__svara_teks_mulai_dengan:
  mov (%rdi), %rcx
  mov (%rsi), %rdx
  cmp %rcx, %rdx
  jg .Lsvara_mulai_salah
  lea 8(%rdi), %rdi
  lea 8(%rsi), %rsi
  xor %ecx, %ecx
.Lsvara_mulai_loop:
  cmp %rdx, %rcx
  jge .Lsvara_mulai_benar
  movzbl (%rdi,%rcx), %eax
  cmpb (%rsi,%rcx), %al
  jne .Lsvara_mulai_salah
  inc %rcx
  jmp .Lsvara_mulai_loop
.Lsvara_mulai_benar:
  mov $1, %rax
  ret
.Lsvara_mulai_salah:
  xor %eax, %eax
  ret

# Apakah teks %rdi diakhiri teks %rsi? Keluaran: %rax 0/1.
__svara_teks_berakhir_dengan:
  mov (%rdi), %rcx
  mov (%rsi), %rdx
  cmp %rcx, %rdx
  jg .Lsvara_akhir_salah
  sub %rdx, %rcx
  lea 8(%rdi,%rcx), %rdi
  lea 8(%rsi), %rsi
  xor %ecx, %ecx
.Lsvara_akhir_loop:
  cmp %rdx, %rcx
  jge .Lsvara_akhir_benar
  movzbl (%rdi,%rcx), %eax
  cmpb (%rsi,%rcx), %al
  jne .Lsvara_akhir_salah
  inc %rcx
  jmp .Lsvara_akhir_loop
.Lsvara_akhir_benar:
  mov $1, %rax
  ret
.Lsvara_akhir_salah:
  xor %eax, %eax
  ret

# Apakah teks %rdi memuat teks %rsi? Keluaran: %rax 0/1.
__svara_teks_berisi:
  mov (%rdi), %r8
  mov (%rsi), %r9
  cmp %r8, %r9
  jg .Lsvara_berisi_salah
  test %r9, %r9
  jz .Lsvara_berisi_benar
  mov %r8, %r10
  sub %r9, %r10
  xor %ecx, %ecx
.Lsvara_berisi_luar:
  cmp %r10, %rcx
  jg .Lsvara_berisi_salah
  xor %eax, %eax
.Lsvara_berisi_dalam:
  cmp %r9, %rax
  jge .Lsvara_berisi_benar
  lea (%rcx,%rax), %r11
  movzbl 8(%rdi,%r11), %edx
  cmpb 8(%rsi,%rax), %dl
  jne .Lsvara_berisi_lanjut
  inc %rax
  jmp .Lsvara_berisi_dalam
.Lsvara_berisi_lanjut:
  inc %rcx
  jmp .Lsvara_berisi_luar
.Lsvara_berisi_benar:
  mov $1, %rax
  ret
.Lsvara_berisi_salah:
  xor %eax, %eax
  ret

# Indeks karakter tempat teks %rsi pertama muncul di %rdi, atau -1.
__svara_teks_cari:
  mov (%rdi), %r8
  mov (%rsi), %r9
  cmp %r8, %r9
  jg .Lsvara_cari_tidak
  test %r9, %r9
  jz .Lsvara_cari_nol
  mov %r8, %r10
  sub %r9, %r10
  xor %ecx, %ecx
.Lsvara_cari_luar:
  cmp %r10, %rcx
  jg .Lsvara_cari_tidak
  xor %eax, %eax
.Lsvara_cari_dalam:
  cmp %r9, %rax
  jge .Lsvara_cari_ketemu
  lea (%rcx,%rax), %r11
  movzbl 8(%rdi,%r11), %edx
  cmpb 8(%rsi,%rax), %dl
  jne .Lsvara_cari_lanjut
  inc %rax
  jmp .Lsvara_cari_dalam
.Lsvara_cari_lanjut:
  inc %rcx
  jmp .Lsvara_cari_luar
.Lsvara_cari_ketemu:
  # Hitung karakter sebelum offset byte %rcx.
  xor %eax, %eax
  xor %r11d, %r11d
.Lsvara_cari_hitung:
  cmp %rcx, %r11
  jge .Lsvara_cari_selesai
  movzbl 8(%rdi,%r11), %edx
  and $0xC0, %dl
  cmp $0x80, %dl
  je .Lsvara_cari_lompat
  inc %rax
.Lsvara_cari_lompat:
  inc %r11
  jmp .Lsvara_cari_hitung
.Lsvara_cari_selesai:
  ret
.Lsvara_cari_nol:
  xor %eax, %eax
  ret
.Lsvara_cari_tidak:
  mov $-1, %rax
  ret

__svara_teks_sama:
  mov (%rdi), %rcx
  cmp (%rsi), %rcx
  jne .Lsvara_teks_beda
  add $8, %rdi
  add $8, %rsi
.Lsvara_teks_loop:
  test %rcx, %rcx
  jz .Lsvara_teks_sama_hasil
  movzbl (%rdi), %eax
  cmpb (%rsi), %al
  jne .Lsvara_teks_beda
  inc %rdi
  inc %rsi
  dec %rcx
  jmp .Lsvara_teks_loop
.Lsvara_teks_sama_hasil:
  mov $1, %rax
  ret
.Lsvara_teks_beda:
  xor %eax, %eax
  ret

__svara_teks_banding:
  mov (%rdi), %rcx
  mov (%rsi), %rdx
  mov %rcx, %r8
  cmp %rdx, %r8
  jbe .Lsvara_banding_min
  mov %rdx, %r8
.Lsvara_banding_min:
  add $8, %rdi
  add $8, %rsi
  xor %r9d, %r9d
.Lsvara_banding_loop:
  cmp %r8, %r9
  jae .Lsvara_banding_prefix
  movzbl (%rdi,%r9), %eax
  movzbl (%rsi,%r9), %r10d
  cmp %r10d, %eax
  jb .Lsvara_banding_kurang
  ja .Lsvara_banding_lebih
  inc %r9
  jmp .Lsvara_banding_loop
.Lsvara_banding_prefix:
  cmp %rdx, %rcx
  jb .Lsvara_banding_kurang
  ja .Lsvara_banding_lebih
  xor %eax, %eax
  ret
.Lsvara_banding_kurang:
  mov $-1, %rax
  ret
.Lsvara_banding_lebih:
  mov $1, %rax
  ret

__svara_cetak_bilangan:
  push %rbp
  mov %rsp, %rbp
  sub $64, %rsp
  mov %rax, %r8
  xor %r9d, %r9d
  test %r8, %r8
  jns .Lsvara_bilangan_positif
  mov $1, %r9d
  neg %r8
.Lsvara_bilangan_positif:
  mov %rbp, %rsi
  mov %r8, %rax
  mov $10, %rcx
.Lsvara_bilangan_loop:
  xor %rdx, %rdx
  div %rcx
  add $48, %dl
  dec %rsi
  mov %dl, (%rsi)
  test %rax, %rax
  jnz .Lsvara_bilangan_loop
  test %r9d, %r9d
  jz .Lsvara_bilangan_tulis
  dec %rsi
  movb $45, (%rsi)
.Lsvara_bilangan_tulis:
  mov %rbp, %rdx
  sub %rsi, %rdx
  mov $1, %rax
  mov $1, %rdi
  syscall
  leave
  ret

__svara_cetak_logika:
  test %rax, %rax
  jz .Lsvara_logika_salah
  lea __svara_benar(%rip), %rsi
  mov $5, %edx
  jmp __svara_tulis
.Lsvara_logika_salah:
  lea __svara_salah(%rip), %rsi
  mov $5, %edx
  jmp __svara_tulis

__svara_pangkat:
  mov $1, %rax
  test %rsi, %rsi
  js .Lsvara_pangkat_selesai
.Lsvara_pangkat_loop:
  test %rsi, %rsi
  jz .Lsvara_pangkat_selesai
  test $1, %sil
  jz .Lsvara_pangkat_lewati
  imul %rdi, %rax
.Lsvara_pangkat_lewati:
  imul %rdi, %rdi
  shr $1, %rsi
  jmp .Lsvara_pangkat_loop
.Lsvara_pangkat_selesai:
  ret

__svara_galat_nol:
  lea __svara_pesan_nol(%rip), %rsi
  mov $PESAN_NOL_PANJANG, %edx
  mov $1, %rax
  mov $2, %rdi
  syscall
  mov $60, %rax
  mov $1, %rdi
  syscall

__svara_galat_langkah:
  lea __svara_pesan_langkah(%rip), %rsi
  mov $PESAN_LANGKAH_PANJANG, %edx
  mov $1, %rax
  mov $2, %rdi
  syscall
  mov $60, %rax
  mov $1, %rdi
  syscall

# Arena bump allocator. Ukuran selalu dibulatkan ke 8 byte.
# Masukan: %rdi = ukuran. Keluaran: %rax = pointer.
__svara_alokasi:
  add $7, %rdi
  and $-8, %rdi
  lea __svara_arena_offset(%rip), %rcx
  mov (%rcx), %rax
  lea (%rax,%rdi), %rdx
  cmp $1048576, %rdx
  ja .Lsvara_arena_habis
  mov %rdx, (%rcx)
  lea __svara_arena(%rip), %rcx
  add %rcx, %rax
  ret
.Lsvara_arena_habis:
  lea __svara_pesan_arena(%rip), %rsi
  mov $PESAN_ARENA_PANJANG, %edx
  mov $1, %rax
  mov $2, %rdi
  syscall
  mov $60, %rax
  mov $1, %rdi
  syscall

# Gabungkan dua teks [panjang][byte]. Masukan: %rdi, %rsi.
__svara_gabung_teks:
  push %rbp
  mov %rsp, %rbp
  push %rbx
  push %r12
  push %r13
  push %r14
  mov %rdi, %rbx
  mov %rsi, %r12
  mov (%rbx), %r13
  mov (%r12), %r14
  lea 8(%r13,%r14), %rdi
  call __svara_alokasi
  mov %rax, %r8
  mov %r13, %rcx
  add %r14, %rcx
  mov %rcx, (%rax)
  lea 8(%rax), %rdi
  lea 8(%rbx), %rsi
  mov %r13, %rcx
  rep movsb
  lea 8(%r12), %rsi
  mov %r14, %rcx
  rep movsb
  mov %r8, %rax
  pop %r14
  pop %r13
  pop %r12
  pop %rbx
  leave
  ret

# Ubah bilangan bertanda di %rax menjadi teks [panjang][byte].
__svara_bilangan_ke_teks:
  push %rbp
  mov %rsp, %rbp
  push %rbx
  push %r12
  push %r13
  push %r14
  sub $32, %rsp
  mov %rax, %r9
  xor %r10d, %r10d
  test %r9, %r9
  jns .Lsvara_bilangan_ke_teks_format
  mov $1, %r10d
  neg %r9
.Lsvara_bilangan_ke_teks_format:
  lea 32(%rsp), %r12
  mov %r12, %rsi
  mov %r9, %rax
  mov $10, %rcx
.Lsvara_bilangan_ke_teks_loop:
  xor %rdx, %rdx
  div %rcx
  add $48, %dl
  dec %rsi
  mov %dl, (%rsi)
  test %rax, %rax
  jnz .Lsvara_bilangan_ke_teks_loop
  test %r10d, %r10d
  jz .Lsvara_bilangan_ke_teks_copy
  dec %rsi
  movb $45, (%rsi)
.Lsvara_bilangan_ke_teks_copy:
  mov %rsi, %r13
  mov %r12, %r14
  sub %r13, %r14
  lea 8(%r14), %rdi
  call __svara_alokasi
  mov %rax, %rbx
  mov %r14, (%rax)
  lea 8(%rax), %rdi
  mov %r13, %rsi
  mov %r14, %rcx
  rep movsb
  mov %rbx, %rax
  add $32, %rsp
  pop %r14
  pop %r13
  pop %r12
  pop %rbx
  leave
  ret
"#
        .replace("PESAN_NOL_PANJANG", &PESAN_NOL.len().to_string())
        .replace("PESAN_LANGKAH_PANJANG", &PESAN_LANGKAH.len().to_string())
        .replace("PESAN_ARENA_PANJANG", &PESAN_ARENA.len().to_string())
        .replace("PESAN_INDEKS_PANJANG", &PESAN_INDEKS.len().to_string())
        .replace(
            "PESAN_BERKAS_BACA_PANJANG",
            &PESAN_BERKAS_BACA.len().to_string(),
        )
        .replace(
            "PESAN_BERKAS_TULIS_PANJANG",
            &PESAN_BERKAS_TULIS.len().to_string(),
        )
        .replace("PESAN_POTONG_PANJANG", &PESAN_POTONG.len().to_string())
        .replace(
            "PESAN_INDEKS_TEKS_PANJANG",
            &PESAN_INDEKS_TEKS.len().to_string(),
        )
        .replace("PESAN_KARAKTER_PANJANG", &PESAN_KARAKTER.len().to_string());

        self.teks.push_str(&runtime);

        let byte_pesan = PESAN_NOL
            .as_bytes()
            .iter()
            .map(|b| b.to_string())
            .collect::<Vec<_>>()
            .join(", ");

        let byte_pesan_langkah = PESAN_LANGKAH
            .as_bytes()
            .iter()
            .map(|b| b.to_string())
            .collect::<Vec<_>>()
            .join(", ");

        let byte_pesan_arena = PESAN_ARENA
            .as_bytes()
            .iter()
            .map(|b| b.to_string())
            .collect::<Vec<_>>()
            .join(", ");

        let byte_pesan_indeks = PESAN_INDEKS
            .as_bytes()
            .iter()
            .map(|b| b.to_string())
            .collect::<Vec<_>>()
            .join(", ");

        let byte_pesan_berkas_baca = PESAN_BERKAS_BACA
            .as_bytes()
            .iter()
            .map(|b| b.to_string())
            .collect::<Vec<_>>()
            .join(", ");

        let byte_pesan_berkas_tulis = PESAN_BERKAS_TULIS
            .as_bytes()
            .iter()
            .map(|b| b.to_string())
            .collect::<Vec<_>>()
            .join(", ");

        let byte_pesan_potong = PESAN_POTONG
            .as_bytes()
            .iter()
            .map(|b| b.to_string())
            .collect::<Vec<_>>()
            .join(", ");

        let byte_pesan_indeks_teks = PESAN_INDEKS_TEKS
            .as_bytes()
            .iter()
            .map(|b| b.to_string())
            .collect::<Vec<_>>()
            .join(", ");

        let byte_pesan_karakter = PESAN_KARAKTER
            .as_bytes()
            .iter()
            .map(|b| b.to_string())
            .collect::<Vec<_>>()
            .join(", ");

        let _ = writeln!(self.rodata, "  .section .rodata");
        let _ = writeln!(self.rodata, "__svara_spasi:");
        let _ = writeln!(self.rodata, "  .byte 32");
        let _ = writeln!(self.rodata, "__svara_baris:");
        let _ = writeln!(self.rodata, "  .byte 10");
        let _ = writeln!(self.rodata, "__svara_benar:");
        let _ = writeln!(self.rodata, "  .byte 98, 101, 110, 97, 114");
        let _ = writeln!(self.rodata, "__svara_salah:");
        let _ = writeln!(self.rodata, "  .byte 115, 97, 108, 97, 104");
        let _ = writeln!(self.rodata, "  .align 8");
        let _ = writeln!(self.rodata, "__svara_teks_benar:");
        let _ = writeln!(self.rodata, "  .quad 5");
        let _ = writeln!(self.rodata, "  .byte 98, 101, 110, 97, 114");
        let _ = writeln!(self.rodata, "  .align 8");
        let _ = writeln!(self.rodata, "__svara_teks_salah:");
        let _ = writeln!(self.rodata, "  .quad 5");
        let _ = writeln!(self.rodata, "  .byte 115, 97, 108, 97, 104");
        let _ = writeln!(self.rodata, "  .align 8");
        let _ = writeln!(self.rodata, "__svara_teks_kosong:");
        let _ = writeln!(self.rodata, "  .quad 0");
        let _ = writeln!(self.rodata, "  .byte 0");
        let _ = writeln!(self.rodata, "  .align 8");
        let _ = writeln!(self.rodata, "__svara_daftar_kosong:");
        let _ = writeln!(self.rodata, "  .quad 0");
        let _ = writeln!(self.rodata, "__svara_pesan_nol:");
        let _ = writeln!(self.rodata, "  .byte {}", byte_pesan);
        let _ = writeln!(self.rodata, "__svara_pesan_langkah:");
        let _ = writeln!(self.rodata, "  .byte {}", byte_pesan_langkah);
        let _ = writeln!(self.rodata, "__svara_pesan_arena:");
        let _ = writeln!(self.rodata, "  .byte {}", byte_pesan_arena);
        let _ = writeln!(self.rodata, "__svara_pesan_indeks:");
        let _ = writeln!(self.rodata, "  .byte {}", byte_pesan_indeks);
        let _ = writeln!(self.rodata, "__svara_pesan_berkas_baca:");
        let _ = writeln!(self.rodata, "  .byte {}", byte_pesan_berkas_baca);
        let _ = writeln!(self.rodata, "__svara_pesan_berkas_tulis:");
        let _ = writeln!(self.rodata, "  .byte {}", byte_pesan_berkas_tulis);
        let _ = writeln!(self.rodata, "__svara_pesan_potong:");
        let _ = writeln!(self.rodata, "  .byte {}", byte_pesan_potong);
        let _ = writeln!(self.rodata, "__svara_pesan_indeks_teks:");
        let _ = writeln!(self.rodata, "  .byte {}", byte_pesan_indeks_teks);
        let _ = writeln!(self.rodata, "__svara_pesan_karakter:");
        let _ = writeln!(self.rodata, "  .byte {}", byte_pesan_karakter);
        let _ = writeln!(self.rodata, "__svara_buka_daftar:");
        let _ = writeln!(self.rodata, "  .byte 91");
        let _ = writeln!(self.rodata, "__svara_tutup_daftar:");
        let _ = writeln!(self.rodata, "  .byte 93");
        let _ = writeln!(self.rodata, "__svara_pemisah_daftar:");
        let _ = writeln!(self.rodata, "  .byte 44, 32");
        let _ = writeln!(self.rodata, "__svara_petik:");
        let _ = writeln!(self.rodata, "  .byte 34");

        let _ = writeln!(self.rodata, "  .section .bss");
        let _ = writeln!(self.rodata, "  .align 16");
        let _ = writeln!(self.rodata, "__svara_arena:");
        let _ = writeln!(self.rodata, "  .skip 1048576");
        let _ = writeln!(self.rodata, "  .align 8");
        let _ = writeln!(self.rodata, "__svara_arena_offset:");
        let _ = writeln!(self.rodata, "  .skip 8");
    }
}

fn bulat_literal(angka: f64) -> Result<i64, Galat> {
    if !angka.is_finite() || angka.fract() != 0.0 {
        return Err(galat(format!(
            "backend natif hanya mendukung bilangan bulat, ditemukan {}",
            angka
        )));
    }

    if angka.abs() > 9_007_199_254_740_992.0 {
        return Err(galat(format!(
            "literal {} melebihi batas aman bilangan bulat natif (2^53)",
            angka
        )));
    }

    Ok(angka as i64)
}

fn nama_pernyataan(pernyataan: &Pernyataan) -> &'static str {
    match pernyataan {
        Pernyataan::Impor(_) => "impor",
        Pernyataan::DeklarasiStruktur { .. } => "struct",
        Pernyataan::DeklarasiTetap { .. } => "tetap",
        Pernyataan::DeklarasiVariabel { .. } => "variabel",
        Pernyataan::UbahVariabel { .. } => "penugasan",
        Pernyataan::UbahIndeks { .. } => "penugasan indeks",
        Pernyataan::UbahDeref { .. } => "penugasan dereference",
        Pernyataan::Ekspresi(_) => "ekspresi",
        Pernyataan::Jika { .. } => "jika",
        Pernyataan::Pilih { .. } => "pilih",
        Pernyataan::Ulang { .. } => "ulang",
        Pernyataan::Untuk { .. } => "untuk",
        Pernyataan::UntukDalam { .. } => "untuk dalam",
        Pernyataan::DeklarasiFungsi { .. } => "fungsi",
        Pernyataan::Kembali(_) => "kembali",
        Pernyataan::Hentikan => "hentikan",
        Pernyataan::Lanjut => "lanjut",
        Pernyataan::Coba { .. } => "coba",
        Pernyataan::Lempar(_) => "lempar",
        Pernyataan::Uji { .. } => "uji",
    }
}
