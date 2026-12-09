use crate::bahasa::ast::{Ekspresi, OperatorBiner, Pernyataan};
use crate::bahasa::lexer::Lexer;
use crate::bahasa::parser::Parser;
use crate::diagnostik::Galat;
use crate::runtime::bawaan::{
    ResponsHttp, jalankan_modul_berkas, jalankan_server_http, panggil_bawaan, tulis_stdout,
};
use crate::runtime::fungsi::Fungsi;
use crate::runtime::lingkungan::Lingkungan;
use crate::runtime::nilai::Nilai;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::rc::Rc;

enum KontrolAlur {
    Normal,
    Kembali(Nilai),
    Hentikan,
    LanjutUlang,
}

/// Hasil satu blok `uji` yang dijalankan lewat mode pengujian.
#[derive(Debug, Clone)]
pub struct HasilUji {
    pub nama: String,
    pub lulus: bool,
    pub pesan: Option<String>,
}

pub struct Evaluator {
    lingkungan: Lingkungan,
    modul_aktif: HashSet<String>,
    tumpukan_modul: Vec<PathBuf>,
    berkas_dimuat: HashSet<PathBuf>,
    argumen: Vec<String>,
}

impl Evaluator {
    pub fn baru() -> Self {
        let jalur_dasar = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
        Self {
            lingkungan: Lingkungan::baru(),
            modul_aktif: HashSet::new(),
            tumpukan_modul: vec![jalur_dasar],
            berkas_dimuat: HashSet::new(),
            argumen: Vec::new(),
        }
    }

    /// Tentukan argumen baris perintah yang terlihat oleh `argumen()`.
    pub fn atur_argumen(&mut self, argumen: Vec<String>) {
        self.argumen = argumen;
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

    /// Jalankan program dalam mode pengujian. Pernyataan biasa tetap
    /// dijalankan sebagai persiapan, sedangkan setiap blok `uji` dijalankan
    /// terpisah dan kegagalannya dicatat tanpa menghentikan uji berikutnya.
    pub fn jalankan_uji(&mut self, program: &[Pernyataan]) -> Result<Vec<HasilUji>, Galat> {
        let mut hasil = Vec::new();

        for pernyataan in program {
            if let Pernyataan::Uji { nama, blok } = pernyataan {
                match self.eksekusi_blok_berscope(blok) {
                    Ok(KontrolAlur::Normal) => hasil.push(HasilUji {
                        nama: nama.clone(),
                        lulus: true,
                        pesan: None,
                    }),
                    Ok(_) => hasil.push(HasilUji {
                        nama: nama.clone(),
                        lulus: false,
                        pesan: Some("blok uji tidak boleh memakai kendali alur".to_string()),
                    }),
                    Err(pesan) => hasil.push(HasilUji {
                        nama: nama.clone(),
                        lulus: false,
                        pesan: Some(pesan),
                    }),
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

        Ok(hasil)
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
        self.lingkungan.dorong_scope();
        let hasil = self.eksekusi_blok(blok);
        self.lingkungan.buang_scope();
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
            Pernyataan::DeklarasiStruktur { .. } => {}
            Pernyataan::DeklarasiTetap { nama, nilai, .. } => {
                let hasil = self.evaluasi_ekspresi(nilai)?;
                self.lingkungan.deklarasikan(nama, hasil, true);
            }
            Pernyataan::DeklarasiVariabel { nama, nilai, .. } => {
                let hasil = self.evaluasi_ekspresi(nilai)?;
                self.lingkungan.deklarasikan(nama, hasil, false);
            }
            Pernyataan::UbahVariabel { nama, nilai } => {
                let hasil = self.evaluasi_ekspresi(nilai)?;
                self.lingkungan.ubah(nama, hasil)?;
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
            Pernyataan::UbahDeref { .. } => {
                return Err(
                    "Galat Tipe: pointer dan dereference hanya didukung backend natif".to_string(),
                );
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
                self.lingkungan.dorong_scope();
                let hasil = self.eksekusi_untuk(
                    inisialisasi.as_deref(),
                    kondisi.as_ref(),
                    langkah.as_deref(),
                    blok,
                );
                self.lingkungan.buang_scope();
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

                self.lingkungan.dorong_scope();
                let hasil = self.eksekusi_untuk_dalam(nama, nama_indeks.as_deref(), item, blok);
                self.lingkungan.buang_scope();
                return hasil;
            }
            Pernyataan::Hentikan => return Ok(KontrolAlur::Hentikan),
            Pernyataan::Lanjut => return Ok(KontrolAlur::LanjutUlang),
            Pernyataan::Coba {
                blok,
                nama_galat,
                blok_tangkap,
                blok_akhirnya,
            } => {
                let hasil = match self.eksekusi_blok_berscope(blok) {
                    Ok(kontrol) => Ok(kontrol),
                    Err(pesan) => match (nama_galat, blok_tangkap) {
                        (Some(nama_galat), Some(blok_tangkap)) => {
                            self.lingkungan.dorong_scope();
                            self.lingkungan
                                .deklarasikan(nama_galat, Nilai::teks(pesan), false);
                            let hasil = self.eksekusi_blok_berscope(blok_tangkap);
                            self.lingkungan.buang_scope();
                            hasil
                        }
                        _ => Err(pesan),
                    },
                };

                return if let Some(blok_akhirnya) = blok_akhirnya {
                    match self.eksekusi_blok_berscope(blok_akhirnya) {
                        Ok(KontrolAlur::Normal) => hasil,
                        Ok(kontrol) => Ok(kontrol),
                        Err(pesan) => Err(pesan),
                    }
                } else {
                    hasil
                };
            }
            Pernyataan::Lempar(ekspresi) => {
                let nilai = self.evaluasi_ekspresi(ekspresi)?;
                return Err(nilai.to_string());
            }
            Pernyataan::DeklarasiFungsi {
                nama,
                parameter,
                blok,
                ..
            } => {
                let fungsi = Fungsi::baru(
                    Some(nama),
                    parameter.clone(),
                    blok.clone(),
                    self.lingkungan.clone(),
                );
                self.lingkungan
                    .deklarasikan(nama, Nilai::Fungsi(Rc::new(fungsi)), false);
            }
            Pernyataan::Uji { .. } => {} // hanya dijalankan lewat mode pengujian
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
            self.lingkungan.deklarasikan(nama, nilai, false);
            if let Some(nama_indeks) = nama_indeks {
                self.lingkungan
                    .deklarasikan(nama_indeks, Nilai::Angka(indeks as f64), false);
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
        self.lingkungan.cari(nama)
    }

    fn panggil_fungsi_pengguna(
        &mut self,
        nama: &str,
        nilai_argumen: Vec<Nilai>,
    ) -> Result<Nilai, String> {
        let nilai = self
            .cari_variabel(nama)
            .ok_or_else(|| format!("Galat: Fungsi '{}' tidak ditemukan!", nama))?;
        self.panggil_nilai(&nilai, nilai_argumen)
    }

    fn panggil_nilai(&mut self, nilai: &Nilai, nilai_argumen: Vec<Nilai>) -> Result<Nilai, String> {
        let Nilai::Fungsi(fungsi) = nilai else {
            return Err(format!(
                "Galat Tipe: Nilai bertipe '{}' bukan fungsi",
                nilai.tipe()
            ));
        };
        self.panggil_definisi(Rc::clone(fungsi), nilai_argumen)
    }

    fn panggil_definisi(
        &mut self,
        fungsi: Rc<Fungsi>,
        nilai_argumen: Vec<Nilai>,
    ) -> Result<Nilai, String> {
        let nama = fungsi.nama_tampilan().to_string();

        let wajib = fungsi.jumlah_wajib();
        let maksimum = fungsi.jumlah_parameter();
        if nilai_argumen.len() < wajib || nilai_argumen.len() > maksimum {
            let kebutuhan = if wajib == maksimum {
                format!("{}", wajib)
            } else {
                format!("antara {} dan {}", wajib, maksimum)
            };
            return Err(format!(
                "Galat Argumen: Fungsi '{}' membutuhkan {} argumen, tetapi diberikan {}",
                nama,
                kebutuhan,
                nilai_argumen.len()
            ));
        }

        // Fungsi berjalan di lingkungan leksikal tempat ia dibuat. Scope
        // parameter baru ditumpuk di atasnya, lalu lingkungan pemanggil
        // dipulihkan setelah selesai (termasuk saat terjadi galat).
        let lingkungan_pemanggil =
            std::mem::replace(&mut self.lingkungan, fungsi.lingkungan().clone());

        let jumlah_diberikan = nilai_argumen.len();
        let hasil_eksekusi = (|| -> Result<KontrolAlur, String> {
            self.lingkungan.dorong_scope();

            for (parameter, nilai) in fungsi.parameter().iter().zip(nilai_argumen) {
                self.lingkungan.deklarasikan(&parameter.nama, nilai, false);
            }

            // Nilai bawaan dievaluasi di scope pemanggilan fungsi agar bisa
            // merujuk parameter sebelumnya, misalnya `b = a + 1`.
            for parameter in &fungsi.parameter()[jumlah_diberikan..] {
                let nilai = match &parameter.bawaan {
                    Some(ekspresi) => self.evaluasi_ekspresi(ekspresi)?,
                    None => Nilai::Kosong,
                };
                self.lingkungan.deklarasikan(&parameter.nama, nilai, false);
            }

            self.eksekusi_blok(fungsi.blok())
        })();

        self.lingkungan = lingkungan_pemanggil;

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

    /// Fungsi bawaan yang butuh memanggil fungsi lain: `panggil`, `peta`,
    /// `saring`, dan `lipat`. Ditaruh di evaluator karena butuh akses ke
    /// mekanisme pemanggilan dan lingkungan.
    fn panggil_khusus(&mut self, nama: &str, args: &[Nilai]) -> Result<Option<Nilai>, String> {
        match nama {
            "argumen" => {
                if !args.is_empty() {
                    return Err(format!(
                        "Galat Argumen: 'argumen' tidak menerima argumen, diberikan {}",
                        args.len()
                    ));
                }
                Ok(Some(Nilai::daftar(
                    self.argumen.iter().map(Nilai::teks).collect(),
                )))
            }
            "panggil" => {
                if args.is_empty() {
                    return Err(
                        "Galat Argumen: 'panggil' membutuhkan fungsi dan argumen".to_string()
                    );
                }
                let hasil = self.panggil_nilai(&args[0], args[1..].to_vec())?;
                Ok(Some(hasil))
            }
            "peta" | "saring" => {
                if args.len() != 2 {
                    return Err(format!(
                        "Galat Argumen: '{}' membutuhkan 2 argumen, diberikan {}",
                        nama,
                        args.len()
                    ));
                }
                let item = self.item_iterasi(args[0].clone())?;
                let fungsi = args[1].clone();
                let mut hasil = Vec::with_capacity(item.len());

                for nilai in item {
                    let dipetakan = self.panggil_nilai(&fungsi, vec![nilai.clone()])?;
                    if nama == "peta" {
                        hasil.push(dipetakan);
                    } else {
                        match dipetakan {
                            Nilai::Logika(true) => hasil.push(nilai),
                            Nilai::Logika(false) => {}
                            lain => {
                                return Err(format!(
                                    "Galat Tipe: fungsi 'saring' harus mengembalikan logika, bukan '{}'",
                                    lain.tipe()
                                ));
                            }
                        }
                    }
                }

                Ok(Some(Nilai::daftar(hasil)))
            }
            "lipat" => {
                if args.len() != 3 {
                    return Err(format!(
                        "Galat Argumen: 'lipat' membutuhkan 3 argumen, diberikan {}",
                        args.len()
                    ));
                }
                let item = self.item_iterasi(args[0].clone())?;
                let mut akumulasi = args[1].clone();
                let fungsi = args[2].clone();

                for nilai in item {
                    akumulasi = self.panggil_nilai(&fungsi, vec![akumulasi, nilai])?;
                }

                Ok(Some(akumulasi))
            }
            "setiap" => {
                if args.len() != 2 {
                    return Err(format!(
                        "Galat Argumen: 'setiap' membutuhkan 2 argumen, diberikan {}",
                        args.len()
                    ));
                }
                let item = self.item_iterasi(args[0].clone())?;
                let fungsi = args[1].clone();
                for nilai in item {
                    self.panggil_nilai(&fungsi, vec![nilai])?;
                }
                Ok(Some(Nilai::Kosong))
            }
            "temukan" | "temukan_indeks" => {
                if args.len() != 2 {
                    return Err(format!(
                        "Galat Argumen: '{}' membutuhkan 2 argumen, diberikan {}",
                        nama,
                        args.len()
                    ));
                }
                let item = self.item_iterasi(args[0].clone())?;
                let fungsi = args[1].clone();
                for (indeks, nilai) in item.into_iter().enumerate() {
                    if self.panggil_predikat(&fungsi, nilai.clone(), nama)? {
                        return Ok(Some(if nama == "temukan" {
                            nilai
                        } else {
                            Nilai::Angka(indeks as f64)
                        }));
                    }
                }
                Ok(Some(if nama == "temukan" {
                    Nilai::Kosong
                } else {
                    Nilai::Angka(-1.0)
                }))
            }
            "hitung_saring" => {
                if args.len() != 2 {
                    return Err(format!(
                        "Galat Argumen: 'hitung_saring' membutuhkan 2 argumen, diberikan {}",
                        args.len()
                    ));
                }
                let item = self.item_iterasi(args[0].clone())?;
                let fungsi = args[1].clone();
                let mut jumlah = 0;
                for nilai in item {
                    if self.panggil_predikat(&fungsi, nilai, "hitung_saring")? {
                        jumlah += 1;
                    }
                }
                Ok(Some(Nilai::Angka(jumlah as f64)))
            }
            "ambil_selama" | "buang_selama" => {
                if args.len() != 2 {
                    return Err(format!(
                        "Galat Argumen: '{}' membutuhkan 2 argumen, diberikan {}",
                        nama,
                        args.len()
                    ));
                }
                let item = self.item_iterasi(args[0].clone())?;
                let fungsi = args[1].clone();
                let mut hasil = Vec::new();
                let mut membuang = nama == "buang_selama";

                for nilai in item {
                    if membuang {
                        if self.panggil_predikat(&fungsi, nilai.clone(), nama)? {
                            continue;
                        }
                        membuang = false;
                        hasil.push(nilai);
                    } else if nama == "ambil_selama" {
                        if !self.panggil_predikat(&fungsi, nilai.clone(), nama)? {
                            break;
                        }
                        hasil.push(nilai);
                    } else {
                        hasil.push(nilai);
                    }
                }

                Ok(Some(Nilai::daftar(hasil)))
            }
            "peta_datar" => {
                if args.len() != 2 {
                    return Err(format!(
                        "Galat Argumen: 'peta_datar' membutuhkan 2 argumen, diberikan {}",
                        args.len()
                    ));
                }
                let item = self.item_iterasi(args[0].clone())?;
                let fungsi = args[1].clone();
                let mut hasil = Vec::new();
                for nilai in item {
                    let dipetakan = self.panggil_nilai(&fungsi, vec![nilai])?;
                    hasil.extend(self.item_iterasi(dipetakan)?);
                }
                Ok(Some(Nilai::daftar(hasil)))
            }
            "urutkan_dengan" => {
                if args.len() != 2 {
                    return Err(format!(
                        "Galat Argumen: 'urutkan_dengan' membutuhkan 2 argumen, diberikan {}",
                        args.len()
                    ));
                }
                let item = self.item_iterasi(args[0].clone())?;
                let fungsi = args[1].clone();
                let mut pasangan = Vec::with_capacity(item.len());

                for nilai in item {
                    let kunci = self.panggil_nilai(&fungsi, vec![nilai.clone()])?;
                    if !matches!(kunci, Nilai::Angka(_) | Nilai::Teks(_)) {
                        return Err(format!(
                            "Galat Tipe: kunci 'urutkan_dengan' harus angka atau teks, bukan '{}'",
                            kunci.tipe()
                        ));
                    }
                    pasangan.push((kunci, nilai));
                }

                pasangan.sort_by(|(kiri, _), (kanan, _)| match (kiri, kanan) {
                    (Nilai::Angka(a), Nilai::Angka(b)) => {
                        a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal)
                    }
                    (Nilai::Teks(a), Nilai::Teks(b)) => a.cmp(b),
                    _ => std::cmp::Ordering::Equal,
                });

                Ok(Some(Nilai::daftar(
                    pasangan.into_iter().map(|(_, nilai)| nilai).collect(),
                )))
            }
            "kelompokkan" => {
                if args.len() != 2 {
                    return Err(format!(
                        "Galat Argumen: 'kelompokkan' membutuhkan 2 argumen, diberikan {}",
                        args.len()
                    ));
                }
                let item = self.item_iterasi(args[0].clone())?;
                let fungsi = args[1].clone();
                let mut kelompok: HashMap<String, Vec<Nilai>> = HashMap::new();

                for nilai in item {
                    let kunci = self.panggil_nilai(&fungsi, vec![nilai.clone()])?;
                    kelompok.entry(kunci.to_string()).or_default().push(nilai);
                }

                Ok(Some(Nilai::kamus(
                    kelompok
                        .into_iter()
                        .map(|(kunci, isi)| (kunci, Nilai::daftar(isi)))
                        .collect(),
                )))
            }
            "peta_kamus" | "saring_kamus" => {
                if args.len() != 2 {
                    return Err(format!(
                        "Galat Argumen: '{}' membutuhkan 2 argumen, diberikan {}",
                        nama,
                        args.len()
                    ));
                }
                let isi = match &args[0] {
                    Nilai::Kamus(kamus) => kamus.borrow().clone(),
                    lain => {
                        return Err(format!(
                            "Galat Tipe: '{}' membutuhkan kamus, bukan '{}'",
                            nama,
                            lain.tipe()
                        ));
                    }
                };
                let fungsi = args[1].clone();
                let mut kunci: Vec<String> = isi.keys().cloned().collect();
                kunci.sort();
                let mut hasil = HashMap::new();

                for kunci in kunci {
                    let nilai = isi[&kunci].clone();
                    let hasil_panggil = self
                        .panggil_nilai(&fungsi, vec![Nilai::teks(kunci.clone()), nilai.clone()])?;
                    if nama == "peta_kamus" {
                        hasil.insert(kunci, hasil_panggil);
                    } else {
                        match hasil_panggil {
                            Nilai::Logika(true) => {
                                hasil.insert(kunci, nilai);
                            }
                            Nilai::Logika(false) => {}
                            lain => {
                                return Err(format!(
                                    "Galat Tipe: fungsi 'saring_kamus' harus mengembalikan logika, bukan '{}'",
                                    lain.tipe()
                                ));
                            }
                        }
                    }
                }

                Ok(Some(Nilai::kamus(hasil)))
            }
            _ => Ok(None),
        }
    }

    fn panggil_predikat(
        &mut self,
        fungsi: &Nilai,
        item: Nilai,
        nama: &str,
    ) -> Result<bool, String> {
        match self.panggil_nilai(fungsi, vec![item])? {
            Nilai::Logika(nilai) => Ok(nilai),
            lain => Err(format!(
                "Galat Tipe: fungsi '{}' harus mengembalikan logika, bukan '{}'",
                nama,
                lain.tipe()
            )),
        }
    }

    fn evaluasi_ekspresi(&mut self, ekspresi: &Ekspresi) -> Result<Nilai, String> {
        match ekspresi {
            Ekspresi::Angka(n) => Ok(Nilai::Angka(*n)),
            Ekspresi::Teks(s) => Ok(Nilai::teks(s)),
            Ekspresi::Logika(b) => Ok(Nilai::Logika(*b)),
            Ekspresi::Kosong => Ok(Nilai::Kosong),
            Ekspresi::FungsiAnonim { parameter, blok } => Ok(Nilai::Fungsi(Rc::new(Fungsi::baru(
                None,
                parameter.clone(),
                blok.clone(),
                self.lingkungan.clone(),
            )))),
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
            Ekspresi::Struktur { bidang, .. } => {
                let mut isi = HashMap::with_capacity(bidang.len());
                for (kunci, ekspresi) in bidang {
                    isi.insert(kunci.clone(), self.evaluasi_ekspresi(ekspresi)?);
                }
                Ok(Nilai::kamus(isi))
            }
            Ekspresi::Alamat(_) | Ekspresi::Deref(_) => Err(
                "Galat Tipe: pointer dan dereference hanya didukung backend natif".to_string(),
            ),
            Ekspresi::Indeks { objek, indeks } => {
                let nilai_objek = self.evaluasi_ekspresi(objek)?;
                let nilai_indeks = self.evaluasi_ekspresi(indeks)?;
                nilai_objek.ambil_indeks(&nilai_indeks)
            }
            Ekspresi::Kondisional {
                kondisi,
                jika_benar,
                jika_salah,
            } => match self.evaluasi_ekspresi(kondisi)? {
                Nilai::Logika(true) => self.evaluasi_ekspresi(jika_benar),
                Nilai::Logika(false) => self.evaluasi_ekspresi(jika_salah),
                _ => Err("Galat Tipe: Kondisi ekspresi kondisional harus logika".to_string()),
            },
            Ekspresi::Tidak(ekspresi) => match self.evaluasi_ekspresi(ekspresi)? {
                Nilai::Logika(b) => Ok(Nilai::Logika(!b)),
                _ => Err("Galat Tipe: Operator 'tidak' membutuhkan nilai logika".to_string()),
            },
            Ekspresi::Negasi(ekspresi) => match self.evaluasi_ekspresi(ekspresi)? {
                Nilai::Angka(n) => Ok(Nilai::Angka(-n)),
                _ => Err("Galat Tipe: Operator minus hanya dapat digunakan pada angka".to_string()),
            },
            Ekspresi::BitTidak(ekspresi) => match self.evaluasi_ekspresi(ekspresi)? {
                Nilai::Angka(n) => Ok(Nilai::Angka((!(n as i64)) as f64)),
                _ => Err(
                    "Galat Tipe: Operator '~' hanya dapat digunakan pada angka".to_string(),
                ),
            },
            Ekspresi::Identitas(nama) => self
                .cari_variabel(nama)
                .ok_or_else(|| format!("Galat Memori: Variabel '{}' tidak ditemukan!", nama)),
            Ekspresi::PanggilFungsi { nama, argumen } => {
                let mut nilai_argumen = Vec::new();
                for arg in argumen {
                    nilai_argumen.push(self.evaluasi_ekspresi(arg)?);
                }

                // 1. Variabel yang berisi fungsi (termasuk closure)
                if let Some(nilai) = self.cari_variabel(nama)
                    && matches!(nilai, Nilai::Fungsi(_))
                {
                    return self.panggil_nilai(&nilai, nilai_argumen);
                }

                // 2. Fungsi bawaan yang butuh memanggil fungsi lain
                if let Some(hasil) = self.panggil_khusus(nama, &nilai_argumen)? {
                    return Ok(hasil);
                }

                // 3. Fungsi bawaan inti
                if let Some(hasil) = panggil_bawaan(nama, &nilai_argumen)? {
                    return Ok(hasil);
                }

                // 4. Modul svara:berkas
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
                        respons_http(res)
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
                // `kiri ?? kanan` hanya mengevaluasi kanan bila kiri `kosong`.
                if matches!(operator, OperatorBiner::GabungKosong) {
                    let nilai_kiri = self.evaluasi_ekspresi(kiri)?;
                    return if matches!(nilai_kiri, Nilai::Kosong) {
                        self.evaluasi_ekspresi(kanan)
                    } else {
                        Ok(nilai_kiri)
                    };
                }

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
                    (Nilai::Angka(a), OperatorBiner::Pangkat, Nilai::Angka(b)) => {
                        Ok(Nilai::Angka(a.powf(b)))
                    }
                    (Nilai::Angka(a), OperatorBiner::BitDan, Nilai::Angka(b)) => {
                        Ok(Nilai::Angka(((a as i64) & (b as i64)) as f64))
                    }
                    (Nilai::Angka(a), OperatorBiner::BitAtau, Nilai::Angka(b)) => {
                        Ok(Nilai::Angka(((a as i64) | (b as i64)) as f64))
                    }
                    (Nilai::Angka(a), OperatorBiner::BitXor, Nilai::Angka(b)) => {
                        Ok(Nilai::Angka(((a as i64) ^ (b as i64)) as f64))
                    }
                    (Nilai::Angka(a), OperatorBiner::GeserKiri, Nilai::Angka(b)) => Ok(Nilai::Angka(
                        ((a as i64) << ((b as u32) & 63)) as f64,
                    )),
                    (Nilai::Angka(a), OperatorBiner::GeserKanan, Nilai::Angka(b)) => Ok(Nilai::Angka(
                        ((a as i64) >> ((b as u32) & 63)) as f64,
                    )),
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

/// Ubah nilai hasil handler HTTP menjadi respons terstruktur.
///
/// Bentuk yang didukung:
/// - teks: body dengan status 200
/// - `[status, body]`
/// - `{status: 201, headers: {...}, body: "..."}` atau `tipe_konten`
fn respons_http(nilai: Nilai) -> Result<ResponsHttp, String> {
    match nilai {
        Nilai::Teks(body) => Ok(ResponsHttp::teks(body.to_string())),
        Nilai::Kosong => Ok(ResponsHttp::teks("")),
        Nilai::Daftar(daftar) => {
            let isi = daftar.borrow();
            if isi.len() != 2 {
                return Err("Galat HTTP: respons daftar harus berbentuk [status, body]".to_string());
            }
            Ok(ResponsHttp {
                status: status_http(&isi[0])?,
                headers: Vec::new(),
                body: isi[1].to_string(),
            })
        }
        Nilai::Kamus(kamus) => {
            let isi = kamus.borrow();
            let status = match isi.get("status") {
                Some(nilai) => status_http(nilai)?,
                None => 200,
            };
            let body = isi
                .get("body")
                .map(|nilai| nilai.to_string())
                .unwrap_or_default();
            let mut headers = Vec::new();

            if let Some(Nilai::Kamus(header)) = isi.get("headers") {
                for (nama, nilai) in header.borrow().iter() {
                    headers.push((nama.clone(), nilai.to_string()));
                }
            }
            if let Some(nilai) = isi.get("tipe_konten") {
                headers.push(("Content-Type".to_string(), nilai.to_string()));
            }

            Ok(ResponsHttp {
                status,
                headers,
                body,
            })
        }
        lain => Ok(ResponsHttp::teks(lain.to_string())),
    }
}

fn status_http(nilai: &Nilai) -> Result<u16, String> {
    match nilai {
        Nilai::Angka(angka)
            if angka.is_finite() && angka.fract() == 0.0 && (100.0..=599.0).contains(angka) =>
        {
            Ok(*angka as u16)
        }
        lain => Err(format!(
            "Galat HTTP: status harus angka bulat 100-599, bukan '{}'",
            lain
        )),
    }
}
