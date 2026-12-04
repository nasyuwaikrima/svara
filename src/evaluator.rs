use crate::ast::{Ekspresi, OperatorBiner, Pernyataan};
use crate::galat::Galat;
use crate::nilai::Nilai;
use crate::stdlib::{jalankan_modul_berkas, jalankan_server_http};
use std::collections::{HashMap, HashSet};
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
    Lanjut,
    Kembali(Nilai),
}

pub struct Evaluator {
    tumpukan_scope: Vec<HashMap<String, EntriMemori>>,
    daftar_fungsi: HashMap<String, Rc<DefinisiFungsi>>,
    modul_aktif: HashSet<String>,
}

impl Evaluator {
    pub fn baru() -> Self {
        Self {
            tumpukan_scope: vec![HashMap::new()],
            daftar_fungsi: HashMap::new(),
            modul_aktif: HashSet::new(),
        }
    }

    pub fn jalankan(&mut self, program: &[Pernyataan]) -> Result<(), Galat> {
        self.eksekusi_blok(program).map_err(Galat::runtime)?;
        Ok(())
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
            match self.eksekusi_pernyataan(pernyataan)? {
                KontrolAlur::Lanjut => {}
                KontrolAlur::Kembali(val) => return Ok(KontrolAlur::Kembali(val)),
            }
        }
        Ok(KontrolAlur::Lanjut)
    }

    fn eksekusi_pernyataan(&mut self, pernyataan: &Pernyataan) -> Result<KontrolAlur, String> {
        match pernyataan {
            Pernyataan::Impor(nama_modul) => match nama_modul.as_str() {
                "svara:berkas" | "svara:http" => {
                    self.modul_aktif.insert(nama_modul.clone());
                }
                _ => {
                    return Err(format!(
                        "Galat Impor: Modul '{}' tidak ditemukan!",
                        nama_modul
                    ));
                }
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
                        return Ok(KontrolAlur::Lanjut);
                    }
                }
                return Err(format!(
                    "Galat Memori: Variabel '{}' belum dideklarasikan!",
                    nama
                ));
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
            Pernyataan::Ulang { kondisi, blok } => loop {
                let hasil_kondisi = self.evaluasi_ekspresi(kondisi)?;
                match hasil_kondisi {
                    Nilai::Logika(true) => {
                        if let KontrolAlur::Kembali(val) = self.eksekusi_blok_berscope(blok)? {
                            return Ok(KontrolAlur::Kembali(val));
                        }
                    }
                    Nilai::Logika(false) => break,
                    _ => {
                        return Err(
                            "Galat Tipe: Kondisi 'ulang' harus bernilai benar/salah".to_string()
                        );
                    }
                }
            },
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
        Ok(KontrolAlur::Lanjut)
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
            KontrolAlur::Lanjut => Ok(Nilai::Kosong),
        }
    }

    fn evaluasi_ekspresi(&mut self, ekspresi: &Ekspresi) -> Result<Nilai, String> {
        match ekspresi {
            Ekspresi::Angka(n) => Ok(Nilai::Angka(*n)),
            Ekspresi::Teks(s) => Ok(Nilai::teks(s)),
            Ekspresi::Logika(b) => Ok(Nilai::Logika(*b)),
            Ekspresi::Kosong => Ok(Nilai::Kosong),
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

                // 1. Fungsi Bawaan Inti: cetak(...)
                if nama == "cetak" {
                    let bagian: Vec<String> = nilai_argumen.iter().map(|v| v.to_string()).collect();
                    println!("{}", bagian.join(" "));
                    return Ok(Nilai::Kosong);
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
