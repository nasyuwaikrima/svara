use crate::bahasa::ast::{Ekspresi, OperatorBiner, Pernyataan};
use crate::bahasa::lexer::Lexer;
use crate::bahasa::parser::Parser;
use crate::diagnostik::Galat;
use crate::runtime::bawaan::{
    jalankan_modul_berkas, jalankan_server_http, panggil_bawaan, tulis_stdout,
};
use crate::runtime::nilai::Nilai;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::rc::Rc;

#[derive(Clone)]
struct EntriMemori {
    nilai: Nilai,
    konstan: bool,
}

#[derive(Clone)]
struct DefinisiFungsi {
    parameter: Rc<[String]>,
    blok: Rc<Vec<Pernyataan>>,
}

enum KontrolAlur {
    Normal,
    Kembali(Nilai),
    Hentikan,
    LanjutUlang,
}

pub struct Evaluator {
    tumpukan_scope: Vec<HashMap<String, EntriMemori>>,
    daftar_fungsi: HashMap<String, Rc<DefinisiFungsi>>,
    modul_aktif: HashSet<String>,
    tumpukan_modul: Vec<PathBuf>,
    berkas_dimuat: HashSet<PathBuf>,
}

impl Evaluator {
    pub fn baru() -> Self {
        let jalur_dasar = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
        Self {
            tumpukan_scope: vec![HashMap::new()],
            daftar_fungsi: HashMap::new(),
            modul_aktif: HashSet::new(),
            tumpukan_modul: vec![jalur_dasar],
            berkas_dimuat: HashSet::new(),
        }
    }

    /// Tentukan folder dasar untuk menyelesaikan `impor` berkas relatif.
    pub fn atur_jalur_dasar(&mut self, jalur: PathBuf) {
        self.tumpukan_modul = vec![jalur];
    }

    pub fn jalankan(&mut self, program: &[Pernyataan]) -> Result<(), Galat> {
        match self.eksekusi_blok(program).map_err(Galat::runtime)? {
            KontrolAlur::Normal => Ok(()),
            KontrolAlur::Hentikan => Err(Galat::runtime(
                "Galat Alur: 'hentikan' hanya boleh dipakai di dalam perulangan",
            )),
            KontrolAlur::LanjutUlang => Err(Galat::runtime(
                "Galat Alur: 'lanjut' hanya boleh dipakai di dalam perulangan",
            )),
            KontrolAlur::Kembali(_) => Err(Galat::runtime(
                "Galat Alur: 'kembali' hanya boleh dipakai di dalam fungsi",
            )),
        }
    }

    /// Jalankan program dalam mode interaktif: hasil ekspresi level atas
    /// dicetak otomatis (kecuali `kosong`), sementara state tetap hidup.
    pub fn jalankan_interaktif(&mut self, program: &[Pernyataan]) -> Result<(), Galat> {
        for pernyataan in program {
            if let Pernyataan::Ekspresi(ekspresi) = pernyataan {
                match self.evaluasi_ekspresi(ekspresi) {
                    Ok(nilai) => {
                        if !matches!(nilai, Nilai::Kosong) {
                            tulis_stdout(&nilai.to_string()).map_err(Galat::runtime)?;
                        }
                    }
                    Err(pesan) => return Err(Galat::runtime(pesan)),
                }
                continue;
            }

            match self
                .eksekusi_pernyataan(pernyataan)
                .map_err(Galat::runtime)?
            {
                KontrolAlur::Normal => {}
                KontrolAlur::Hentikan => {
                    return Err(Galat::runtime(
                        "Galat Alur: 'hentikan' hanya boleh dipakai di dalam perulangan",
                    ));
                }
                KontrolAlur::LanjutUlang => {
                    return Err(Galat::runtime(
                        "Galat Alur: 'lanjut' hanya boleh dipakai di dalam perulangan",
                    ));
                }
                KontrolAlur::Kembali(_) => {
                    return Err(Galat::runtime(
                        "Galat Alur: 'kembali' hanya boleh dipakai di dalam fungsi",
                    ));
                }
            }
        }
        Ok(())
    }

    /// Muat dan jalankan berkas `.svr` lain sebagai modul. Modul dijalankan
    /// sekali saja; impor berulang diabaikan. Impor relatif diselesaikan dari
    /// folder berkas yang sedang dieksekusi.
    fn impor_berkas(&mut self, jalur: &str) -> Result<(), String> {
        let dasar = self
            .tumpukan_modul
            .last()
            .cloned()
            .unwrap_or_else(|| PathBuf::from("."));
        let kandidat = Path::new(jalur);
        let jalur_penuh = if kandidat.is_absolute() {
            kandidat.to_path_buf()
        } else {
            dasar.join(kandidat)
        };

        let kanonik = fs::canonicalize(&jalur_penuh).map_err(|e| {
            format!(
                "Galat Impor: gagal membuka berkas '{}': {}",
                jalur_penuh.display(),
                e
            )
        })?;

        if !self.berkas_dimuat.insert(kanonik.clone()) {
            return Ok(());
        }

        let sumber = fs::read_to_string(&kanonik).map_err(|e| {
            format!(
                "Galat Impor: gagal membaca berkas '{}': {}",
                kanonik.display(),
                e
            )
        })?;
        let tokens = Lexer::baru(&sumber)
            .tokenisasi()
            .map_err(|galat| format!("Galat di modul '{}': {}", kanonik.display(), galat))?;
        let program = Parser::baru(tokens)
            .urai_program()
            .map_err(|galat| format!("Galat di modul '{}': {}", kanonik.display(), galat))?;

        let folder = kanonik
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_else(|| PathBuf::from("."));
        self.tumpukan_modul.push(folder);

        let hasil = (|| -> Result<(), String> {
            for pernyataan in &program {
                match self.eksekusi_pernyataan(pernyataan)? {
                    KontrolAlur::Normal => {}
                    _ => {
                        return Err(format!(
                            "Galat di modul '{}': perintah alur tidak boleh dipakai di level atas modul",
                            kanonik.display()
                        ));
                    }
                }
            }
            Ok(())
        })();

        self.tumpukan_modul.pop();
        hasil
    }

    /// Eksekusi blok dalam scope baru, lalu buang scope tersebut.
    /// Dipakai untuk blok `jika`/`selainnya`/`ulang` agar variabel yang
    /// dideklarasikan di dalam blok tidak bocor ke luar.
    fn eksekusi_blok_berscope(&mut self, blok: &[Pernyataan]) -> Result<KontrolAlur, String> {
        self.tumpukan_scope.push(HashMap::new());
        let hasil = self.eksekusi_blok(blok);
        self.tumpukan_scope.pop();
        hasil
    }

    fn eksekusi_blok(&mut self, blok: &[Pernyataan]) -> Result<KontrolAlur, String> {
        for pernyataan in blok {
            let hasil = self.eksekusi_pernyataan(pernyataan)?;
            if !matches!(hasil, KontrolAlur::Normal) {
                return Ok(hasil);
            }
        }
        Ok(KontrolAlur::Normal)
    }

    fn eksekusi_pernyataan(&mut self, pernyataan: &Pernyataan) -> Result<KontrolAlur, String> {
        match pernyataan {
            Pernyataan::Impor(nama_modul) => match nama_modul.as_str() {
                "svara:berkas" | "svara:http" => {
                    self.modul_aktif.insert(nama_modul.clone());
                }
                jalur => self.impor_berkas(jalur)?,
            },
            Pernyataan::DeklarasiTetap { nama, nilai } => {
                let hasil = self.evaluasi_ekspresi(nilai)?;
                if let Some(scope_aktif) = self.tumpukan_scope.last_mut() {
                    scope_aktif.insert(
                        nama.clone(),
                        EntriMemori {
                            nilai: hasil,
                            konstan: true,
                        },
                    );
                }
            }
            Pernyataan::DeklarasiVariabel { nama, nilai } => {
                let hasil = self.evaluasi_ekspresi(nilai)?;
                if let Some(scope_aktif) = self.tumpukan_scope.last_mut() {
                    scope_aktif.insert(
                        nama.clone(),
                        EntriMemori {
                            nilai: hasil,
                            konstan: false,
                        },
                    );
                }
            }
            Pernyataan::UbahVariabel { nama, nilai } => {
                let hasil = self.evaluasi_ekspresi(nilai)?;
                for scope in self.tumpukan_scope.iter_mut().rev() {
                    if let Some(entri) = scope.get_mut(nama) {
                        if entri.konstan {
                            return Err(format!(
                                "Galat Memori: Tidak dapat mengubah nilai konstanta 'tetap {}'!",
                                nama
                            ));
                        }
                        entri.nilai = hasil;
                        return Ok(KontrolAlur::Normal);
                    }
                }
                return Err(format!(
                    "Galat Memori: Variabel '{}' belum dideklarasikan!",
                    nama
                ));
            }
            Pernyataan::UbahIndeks {
                objek,
                indeks,
                nilai,
            } => {
                let nilai_objek = self.evaluasi_ekspresi(objek)?;
                let nilai_indeks = self.evaluasi_ekspresi(indeks)?;
                let nilai_baru = self.evaluasi_ekspresi(nilai)?;
                nilai_objek.set_indeks(&nilai_indeks, nilai_baru)?;
            }
            Pernyataan::Ekspresi(expr) => {
                self.evaluasi_ekspresi(expr)?;
            }
            Pernyataan::Jika {
                kondisi,
                blok_jika,
                blok_selainnya,
            } => {
                let hasil_kondisi = self.evaluasi_ekspresi(kondisi)?;
                match hasil_kondisi {
                    Nilai::Logika(true) => return self.eksekusi_blok_berscope(blok_jika),
                    Nilai::Logika(false) => {
                        if let Some(blok) = blok_selainnya {
                            return self.eksekusi_blok_berscope(blok);
                        }
                    }
                    _ => {
                        return Err(
                            "Galat Tipe: Kondisi 'jika' harus bernilai benar/salah".to_string()
                        );
                    }
                }
            }
            Pernyataan::Pilih {
                nilai,
                kasus,
                bawaan,
            } => {
                let target = self.evaluasi_ekspresi(nilai)?;
                for kasus in kasus {
                    let mut cocok = false;
                    for pola in &kasus.pola {
                        if target == self.evaluasi_ekspresi(pola)? {
                            cocok = true;
                            break;
                        }
                    }
                    if cocok {
                        return self.eksekusi_blok_berscope(&kasus.blok);
                    }
                }
                if let Some(blok) = bawaan {
                    return self.eksekusi_blok_berscope(blok);
                }
            }
            Pernyataan::Ulang { kondisi, blok } => loop {
                let hasil_kondisi = self.evaluasi_ekspresi(kondisi)?;
                match hasil_kondisi {
                    Nilai::Logika(true) => match self.eksekusi_blok_berscope(blok)? {
                        KontrolAlur::Normal | KontrolAlur::LanjutUlang => {}
                        KontrolAlur::Kembali(val) => return Ok(KontrolAlur::Kembali(val)),
                        KontrolAlur::Hentikan => break,
                    },
                    Nilai::Logika(false) => break,
                    _ => {
                        return Err(
                            "Galat Tipe: Kondisi 'ulang' harus bernilai benar/salah".to_string()
                        );
                    }
                }
            },
            Pernyataan::Untuk {
                inisialisasi,
                kondisi,
                langkah,
                blok,
            } => {
                self.tumpukan_scope.push(HashMap::new());
                let hasil = self.eksekusi_untuk(
                    inisialisasi.as_deref(),
                    kondisi.as_ref(),
                    langkah.as_deref(),
                    blok,
                );
                self.tumpukan_scope.pop();
                return hasil;
            }
            Pernyataan::UntukDalam {
                nama,
                nama_indeks,
                iterable,
                blok,
            } => {
                let nilai = self.evaluasi_ekspresi(iterable)?;
                let item = self.item_iterasi(nilai)?;

                self.tumpukan_scope.push(HashMap::new());
                let hasil = self.eksekusi_untuk_dalam(nama, nama_indeks.as_deref(), item, blok);
                self.tumpukan_scope.pop();
                return hasil;
            }
            Pernyataan::Hentikan => return Ok(KontrolAlur::Hentikan),
            Pernyataan::Lanjut => return Ok(KontrolAlur::LanjutUlang),
            Pernyataan::Coba {
                blok,
                nama_galat,
                blok_tangkap,
            } => match self.eksekusi_blok_berscope(blok) {
                Ok(kontrol) => return Ok(kontrol),
                Err(pesan) => {
                    self.tumpukan_scope.push(HashMap::new());
                    if let Some(scope) = self.tumpukan_scope.last_mut() {
                        scope.insert(
                            nama_galat.clone(),
                            EntriMemori {
                                nilai: Nilai::teks(pesan),
                                konstan: false,
                            },
                        );
                    }
                    let hasil = self.eksekusi_blok_berscope(blok_tangkap);
                    self.tumpukan_scope.pop();
                    return hasil;
                }
            },
            Pernyataan::Lempar(ekspresi) => {
                let nilai = self.evaluasi_ekspresi(ekspresi)?;
                return Err(nilai.to_string());
            }
            Pernyataan::DeklarasiFungsi {
                nama,
                parameter,
                blok,
            } => {
                self.daftar_fungsi.insert(
                    nama.clone(),
                    Rc::new(DefinisiFungsi {
                        parameter: Rc::from(parameter.clone()),
                        blok: Rc::from(blok.clone()),
                    }),
                );
            }
            Pernyataan::Kembali(ekspresi_opt) => {
                let val = match ekspresi_opt {
                    Some(expr) => self.evaluasi_ekspresi(expr)?,
                    None => Nilai::Kosong,
                };
                return Ok(KontrolAlur::Kembali(val));
            }
        }
        Ok(KontrolAlur::Normal)
    }

    fn eksekusi_untuk(
        &mut self,
        inisialisasi: Option<&Pernyataan>,
        kondisi: Option<&Ekspresi>,
        langkah: Option<&Pernyataan>,
        blok: &[Pernyataan],
    ) -> Result<KontrolAlur, String> {
        if let Some(init) = inisialisasi {
            let hasil = self.eksekusi_pernyataan(init)?;
            if !matches!(hasil, KontrolAlur::Normal) {
                return Ok(hasil);
            }
        }

        loop {
            if let Some(kondisi) = kondisi {
                match self.evaluasi_ekspresi(kondisi)? {
                    Nilai::Logika(true) => {}
                    Nilai::Logika(false) => break,
                    _ => {
                        return Err(
                            "Galat Tipe: Kondisi 'untuk' harus bernilai benar/salah".to_string()
                        );
                    }
                }
            }

            match self.eksekusi_blok_berscope(blok)? {
                KontrolAlur::Normal | KontrolAlur::LanjutUlang => {}
                KontrolAlur::Kembali(val) => return Ok(KontrolAlur::Kembali(val)),
                KontrolAlur::Hentikan => break,
            }

            if let Some(langkah) = langkah {
                let hasil = self.eksekusi_pernyataan(langkah)?;
                if !matches!(hasil, KontrolAlur::Normal) {
                    return Ok(hasil);
                }
            }
        }

        Ok(KontrolAlur::Normal)
    }

    fn eksekusi_untuk_dalam(
        &mut self,
        nama: &str,
        nama_indeks: Option<&str>,
        item: Vec<Nilai>,
        blok: &[Pernyataan],
    ) -> Result<KontrolAlur, String> {
        for (indeks, nilai) in item.into_iter().enumerate() {
            if let Some(scope) = self.tumpukan_scope.last_mut() {
                scope.insert(
                    nama.to_string(),
                    EntriMemori {
                        nilai,
                        konstan: false,
                    },
                );
                if let Some(nama_indeks) = nama_indeks {
                    scope.insert(
                        nama_indeks.to_string(),
                        EntriMemori {
                            nilai: Nilai::Angka(indeks as f64),
                            konstan: false,
                        },
                    );
                }
            }

            match self.eksekusi_blok_berscope(blok)? {
                KontrolAlur::Normal | KontrolAlur::LanjutUlang => {}
                KontrolAlur::Kembali(val) => return Ok(KontrolAlur::Kembali(val)),
                KontrolAlur::Hentikan => break,
            }
        }

        Ok(KontrolAlur::Normal)
    }

    fn item_iterasi(&self, nilai: Nilai) -> Result<Vec<Nilai>, String> {
        match nilai {
            Nilai::Teks(teks) => Ok(teks.chars().map(|c| Nilai::teks(c.to_string())).collect()),
            Nilai::Daftar(daftar) => Ok(daftar.borrow().clone()),
            Nilai::Kamus(kamus) => {
                let mut kunci: Vec<String> = kamus.borrow().keys().cloned().collect();
                kunci.sort();
                Ok(kunci.into_iter().map(Nilai::teks).collect())
            }
            lain => Err(format!(
                "Galat Tipe: Nilai bertipe '{}' tidak dapat diulang dengan 'untuk ... dalam'",
                lain.tipe()
            )),
        }
    }

    fn cari_variabel(&self, nama: &str) -> Option<Nilai> {
        for scope in self.tumpukan_scope.iter().rev() {
            if let Some(entri) = scope.get(nama) {
                return Some(entri.nilai.clone());
            }
        }
        None
    }

    fn panggil_fungsi_pengguna(
        &mut self,
        nama: &str,
        nilai_argumen: Vec<Nilai>,
    ) -> Result<Nilai, String> {
        let definisi = self
            .daftar_fungsi
            .get(nama)
            .cloned()
            .ok_or_else(|| format!("Galat: Fungsi '{}' tidak ditemukan!", nama))?;

        if nilai_argumen.len() != definisi.parameter.len() {
            return Err(format!(
                "Galat Argumen: Fungsi '{}' membutuhkan {} argumen, tetapi diberikan {}",
                nama,
                definisi.parameter.len(),
                nilai_argumen.len()
            ));
        }

        let mut scope_lokal = HashMap::new();
        for (param, val) in definisi.parameter.iter().zip(nilai_argumen) {
            scope_lokal.insert(
                param.clone(),
                EntriMemori {
                    nilai: val,
                    konstan: false,
                },
            );
        }

        self.tumpukan_scope.push(scope_lokal);
        let hasil_eksekusi = self.eksekusi_blok(definisi.blok.as_slice());
        self.tumpukan_scope.pop();

        match hasil_eksekusi? {
            KontrolAlur::Kembali(val) => Ok(val),
            KontrolAlur::Normal => Ok(Nilai::Kosong),
            KontrolAlur::Hentikan => Err(format!(
                "Galat Alur: 'hentikan' di dalam fungsi '{}' tidak berada di dalam perulangan",
                nama
            )),
            KontrolAlur::LanjutUlang => Err(format!(
                "Galat Alur: 'lanjut' di dalam fungsi '{}' tidak berada di dalam perulangan",
                nama
            )),
        }
    }

    fn evaluasi_ekspresi(&mut self, ekspresi: &Ekspresi) -> Result<Nilai, String> {
        match ekspresi {
            Ekspresi::Angka(n) => Ok(Nilai::Angka(*n)),
            Ekspresi::Teks(s) => Ok(Nilai::teks(s)),
            Ekspresi::Logika(b) => Ok(Nilai::Logika(*b)),
            Ekspresi::Kosong => Ok(Nilai::Kosong),
            Ekspresi::Daftar(isi) => {
                let mut nilai = Vec::with_capacity(isi.len());
                for ekspresi in isi {
                    nilai.push(self.evaluasi_ekspresi(ekspresi)?);
                }
                Ok(Nilai::daftar(nilai))
            }
            Ekspresi::Kamus(pasangan) => {
                let mut isi = HashMap::with_capacity(pasangan.len());
                for (kunci, ekspresi) in pasangan {
                    isi.insert(kunci.clone(), self.evaluasi_ekspresi(ekspresi)?);
                }
                Ok(Nilai::kamus(isi))
            }
            Ekspresi::Indeks { objek, indeks } => {
                let nilai_objek = self.evaluasi_ekspresi(objek)?;
                let nilai_indeks = self.evaluasi_ekspresi(indeks)?;
                nilai_objek.ambil_indeks(&nilai_indeks)
            }
            Ekspresi::Tidak(ekspresi) => match self.evaluasi_ekspresi(ekspresi)? {
                Nilai::Logika(b) => Ok(Nilai::Logika(!b)),
                _ => Err("Galat Tipe: Operator 'tidak' membutuhkan nilai logika".to_string()),
            },
            Ekspresi::Negasi(ekspresi) => match self.evaluasi_ekspresi(ekspresi)? {
                Nilai::Angka(n) => Ok(Nilai::Angka(-n)),
                _ => Err("Galat Tipe: Operator minus hanya dapat digunakan pada angka".to_string()),
            },
            Ekspresi::Identitas(nama) => self
                .cari_variabel(nama)
                .ok_or_else(|| format!("Galat Memori: Variabel '{}' tidak ditemukan!", nama)),
            Ekspresi::PanggilFungsi { nama, argumen } => {
                let mut nilai_argumen = Vec::new();
                for arg in argumen {
                    nilai_argumen.push(self.evaluasi_ekspresi(arg)?);
                }

                // 1. Fungsi bawaan inti
                if let Some(hasil) = panggil_bawaan(nama, &nilai_argumen)? {
                    return Ok(hasil);
                }

                // 2. Modul svara:berkas
                if nama.starts_with("berkas_") {
                    if !self.modul_aktif.contains("svara:berkas") {
                        return Err("Galat: Harap tambahkan 'impor \"svara:berkas\"' sebelum memakai fungsi berkas!".to_string());
                    }
                    if let Some(hasil) = jalankan_modul_berkas(nama, &nilai_argumen)? {
                        return Ok(hasil);
                    }
                }

                // 3. Modul svara:http -> http_server(port, "nama_fungsi_handler")
                if nama == "http_server" {
                    if !self.modul_aktif.contains("svara:http") {
                        return Err("Galat: Harap tambahkan 'impor \"svara:http\"' sebelum memakai http_server!".to_string());
                    }
                    if nilai_argumen.len() != 2 {
                        return Err(
                            "http_server membutuhkan 2 argumen: (port, \"nama_fungsi_handler\")"
                                .to_string(),
                        );
                    }
                    let port = match nilai_argumen[0] {
                        Nilai::Angka(p) => p as u16,
                        _ => {
                            return Err(
                                "Argumen pertama http_server harus angka port (misal 8080)"
                                    .to_string(),
                            );
                        }
                    };
                    let nama_handler = nilai_argumen[1].to_string();

                    jalankan_server_http(port, |metode, jalur| {
                        let res = self.panggil_fungsi_pengguna(
                            &nama_handler,
                            vec![Nilai::teks(metode), Nilai::teks(jalur)],
                        )?;
                        Ok(res.to_string())
                    })?;
                    return Ok(Nilai::Kosong);
                }

                // 4. Fungsi Buatan Pengguna
                self.panggil_fungsi_pengguna(nama, nilai_argumen)
            }
            Ekspresi::OperasiBiner {
                kiri,
                operator,
                kanan,
            } => {
                // Operator logika memakai evaluasi hubung-singkat (short-circuit).
                if matches!(operator, OperatorBiner::Dan | OperatorBiner::Atau) {
                    let kiri_benar = match self.evaluasi_ekspresi(kiri)? {
                        Nilai::Logika(b) => b,
                        _ => {
                            return Err(
                                "Galat Tipe: Operator 'dan'/'atau' membutuhkan nilai logika"
                                    .to_string(),
                            );
                        }
                    };

                    let berhenti = match operator {
                        OperatorBiner::Dan => !kiri_benar,
                        OperatorBiner::Atau => kiri_benar,
                        _ => unreachable!(),
                    };
                    if berhenti {
                        return Ok(Nilai::Logika(kiri_benar));
                    }

                    return match self.evaluasi_ekspresi(kanan)? {
                        Nilai::Logika(b) => Ok(Nilai::Logika(b)),
                        _ => Err("Galat Tipe: Operator 'dan'/'atau' membutuhkan nilai logika"
                            .to_string()),
                    };
                }

                let val_kiri = self.evaluasi_ekspresi(kiri)?;
                let val_kanan = self.evaluasi_ekspresi(kanan)?;

                if matches!(operator, OperatorBiner::SamaSama) {
                    return Ok(Nilai::Logika(val_kiri == val_kanan));
                }
                if matches!(operator, OperatorBiner::TidakSama) {
                    return Ok(Nilai::Logika(val_kiri != val_kanan));
                }

                match (val_kiri, operator, val_kanan) {
                    (Nilai::Angka(a), OperatorBiner::Tambah, Nilai::Angka(b)) => {
                        Ok(Nilai::Angka(a + b))
                    }
                    (Nilai::Angka(a), OperatorBiner::Kurang, Nilai::Angka(b)) => {
                        Ok(Nilai::Angka(a - b))
                    }
                    (Nilai::Angka(a), OperatorBiner::Kali, Nilai::Angka(b)) => {
                        Ok(Nilai::Angka(a * b))
                    }
                    (Nilai::Angka(a), OperatorBiner::Bagi, Nilai::Angka(b)) => {
                        if b == 0.0 {
                            Err("Galat Matematika: Pembagian dengan nol!".to_string())
                        } else {
                            Ok(Nilai::Angka(a / b))
                        }
                    }
                    (Nilai::Angka(a), OperatorBiner::Modulo, Nilai::Angka(b)) => {
                        if b == 0.0 {
                            Err("Galat Matematika: Modulo dengan nol!".to_string())
                        } else {
                            Ok(Nilai::Angka(a % b))
                        }
                    }
                    (Nilai::Angka(a), OperatorBiner::LebihBesar, Nilai::Angka(b)) => {
                        Ok(Nilai::Logika(a > b))
                    }
                    (Nilai::Angka(a), OperatorBiner::LebihKecil, Nilai::Angka(b)) => {
                        Ok(Nilai::Logika(a < b))
                    }
                    (Nilai::Angka(a), OperatorBiner::LebihBesarSama, Nilai::Angka(b)) => {
                        Ok(Nilai::Logika(a >= b))
                    }
                    (Nilai::Angka(a), OperatorBiner::LebihKecilSama, Nilai::Angka(b)) => {
                        Ok(Nilai::Logika(a <= b))
                    }
                    (Nilai::Teks(a), OperatorBiner::LebihBesar, Nilai::Teks(b)) => {
                        Ok(Nilai::Logika(a > b))
                    }
                    (Nilai::Teks(a), OperatorBiner::LebihKecil, Nilai::Teks(b)) => {
                        Ok(Nilai::Logika(a < b))
                    }
                    (Nilai::Teks(a), OperatorBiner::LebihBesarSama, Nilai::Teks(b)) => {
                        Ok(Nilai::Logika(a >= b))
                    }
                    (Nilai::Teks(a), OperatorBiner::LebihKecilSama, Nilai::Teks(b)) => {
                        Ok(Nilai::Logika(a <= b))
                    }
                    (Nilai::Daftar(a), OperatorBiner::Tambah, Nilai::Daftar(b)) => {
                        let mut hasil = a.borrow().clone();
                        hasil.extend(b.borrow().iter().cloned());
                        Ok(Nilai::daftar(hasil))
                    }
                    (Nilai::Kamus(a), OperatorBiner::Tambah, Nilai::Kamus(b)) => {
                        let mut hasil = a.borrow().clone();
                        hasil.extend(b.borrow().iter().map(|(k, v)| (k.clone(), v.clone())));
                        Ok(Nilai::kamus(hasil))
                    }
                    (Nilai::Teks(a), OperatorBiner::Tambah, b) => {
                        Ok(Nilai::teks(format!("{}{}", a, b)))
                    }
                    (a, OperatorBiner::Tambah, Nilai::Teks(b)) => {
                        Ok(Nilai::teks(format!("{}{}", a, b)))
                    }
                    _ => Err(
                        "Galat Tipe: Operasi tidak didukung antar tipe data tersebut".to_string(),
                    ),
                }
            }
        }
    }
}
