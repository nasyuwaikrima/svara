use crate::ast::{Ekspresi, OperatorBiner, Pernyataan};
use std::collections::HashMap;
use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub enum Nilai {
    Angka(f64),
    Teks(String),
    Logika(bool),
    Kosong,
}

impl fmt::Display for Nilai {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Nilai::Angka(n) => {
                if n.fract() == 0.0 {
                    write!(f, "{}", *n as i64)
                } else {
                    write!(f, "{}", n)
                }
            }
            Nilai::Teks(s) => write!(f, "{}", s),
            Nilai::Logika(b) => write!(f, "{}", if *b { "benar" } else { "salah" }),
            Nilai::Kosong => write!(f, "kosong"),
        }
    }
}

#[derive(Clone)]
struct EntriMemori {
    nilai: Nilai,
    konstan: bool,
}

#[derive(Clone)]
struct DefinisiFungsi {
    parameter: Vec<String>,
    blok: Vec<Pernyataan>,
}

enum KontrolAlur {
    Lanjut,
    Kembali(Nilai),
}

pub struct Evaluator {
    tumpukan_scope: Vec<HashMap<String, EntriMemori>>,
    daftar_fungsi: HashMap<String, DefinisiFungsi>,
}

impl Evaluator {
    pub fn baru() -> Self {
        Self {
            tumpukan_scope: vec![HashMap::new()], // Scope global
            daftar_fungsi: HashMap::new(),
        }
    }

    pub fn jalankan(&mut self, program: &[Pernyataan]) -> Result<(), String> {
        self.eksekusi_blok(program)?;
        Ok(())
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
            Pernyataan::EkspresiPernyataan(expr) => {
                self.evaluasi_ekspresi(expr)?;
            }
            Pernyataan::Jika {
                kondisi,
                blok_jika,
                blok_selainnya,
            } => {
                let hasil_kondisi = self.evaluasi_ekspresi(kondisi)?;
                match hasil_kondisi {
                    Nilai::Logika(true) => return self.eksekusi_blok(blok_jika),
                    Nilai::Logika(false) => {
                        if let Some(blok) = blok_selainnya {
                            return self.eksekusi_blok(blok);
                        }
                    }
                    _ => {
                        return Err("Galat Tipe: Kondisi 'jika' harus bernilai benar/salah".to_string());
                    }
                }
            }
            Pernyataan::Ulang { kondisi, blok } => {
                loop {
                    let hasil_kondisi = self.evaluasi_ekspresi(kondisi)?;
                    match hasil_kondisi {
                        Nilai::Logika(true) => {
                            if let KontrolAlur::Kembali(val) = self.eksekusi_blok(blok)? {
                                return Ok(KontrolAlur::Kembali(val));
                            }
                        }
                        Nilai::Logika(false) => break,
                        _ => {
                            return Err("Galat Tipe: Kondisi 'ulang' harus bernilai benar/salah".to_string());
                        }
                    }
                }
            }
            Pernyataan::DeklarasiFungsi {
                nama,
                parameter,
                blok,
            } => {
                self.daftar_fungsi.insert(
                    nama.clone(),
                    DefinisiFungsi {
                        parameter: parameter.clone(),
                        blok: blok.clone(),
                    },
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

    fn evaluasi_ekspresi(&mut self, ekspresi: &Ekspresi) -> Result<Nilai, String> {
        match ekspresi {
            Ekspresi::Angka(n) => Ok(Nilai::Angka(*n)),
            Ekspresi::Teks(s) => Ok(Nilai::Teks(s.clone())),
            Ekspresi::Logika(b) => Ok(Nilai::Logika(*b)),
            Ekspresi::Identitas(nama) => self
                .cari_variabel(nama)
                .ok_or_else(|| format!("Galat Memori: Variabel '{}' tidak ditemukan!", nama)),
            Ekspresi::PanggilFungsi { nama, argumen } => {
                // Fungsi Bawaan (Built-in): cetak(...)
                if nama == "cetak" {
                    let mut bagian = Vec::new();
                    for arg in argumen {
                        bagian.push(self.evaluasi_ekspresi(arg)?.to_string());
                    }
                    println!("{}", bagian.join(" "));
                    return Ok(Nilai::Kosong);
                }

                // Fungsi Buatan Pengguna
                let definisi = self
                    .daftar_fungsi
                    .get(nama)
                    .cloned()
                    .ok_or_else(|| format!("Galat: Fungsi '{}' tidak ditemukan!", nama))?;

                if argumen.len() != definisi.parameter.len() {
                    return Err(format!(
                        "Galat Argumen: Fungsi '{}' membutuhkan {} argumen, tetapi diberikan {}",
                        nama,
                        definisi.parameter.len(),
                        argumen.len()
                    ));
                }

                // Evaluasi argumen sebelum masuk scope baru
                let mut nilai_argumen = Vec::new();
                for arg in argumen {
                    nilai_argumen.push(self.evaluasi_ekspresi(arg)?);
                }

                // Buat scope lokal baru untuk eksekusi fungsi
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
                let hasil_eksekusi = self.eksekusi_blok(&definisi.blok);
                self.tumpukan_scope.pop(); // Bersihkan memori lokal setelah fungsi selesai

                match hasil_eksekusi? {
                    KontrolAlur::Kembali(val) => Ok(val),
                    KontrolAlur::Lanjut => Ok(Nilai::Kosong),
                }
            }
            Ekspresi::OperasiBiner { kiri, operator, kanan } => {
                let val_kiri = self.evaluasi_ekspresi(kiri)?;
                let val_kanan = self.evaluasi_ekspresi(kanan)?;

                match (val_kiri, operator, val_kanan) {
                    (Nilai::Angka(a), OperatorBiner::Tambah, Nilai::Angka(b)) => Ok(Nilai::Angka(a + b)),
                    (Nilai::Angka(a), OperatorBiner::Kurang, Nilai::Angka(b)) => Ok(Nilai::Angka(a - b)),
                    (Nilai::Angka(a), OperatorBiner::Kali, Nilai::Angka(b)) => Ok(Nilai::Angka(a * b)),
                    (Nilai::Angka(a), OperatorBiner::Bagi, Nilai::Angka(b)) => {
                        if b == 0.0 {
                            Err("Galat Matematika: Pembagian dengan nol!".to_string())
                        } else {
                            Ok(Nilai::Angka(a / b))
                        }
                    }
                    (Nilai::Angka(a), OperatorBiner::LebihBesar, Nilai::Angka(b)) => Ok(Nilai::Logika(a > b)),
                    (Nilai::Angka(a), OperatorBiner::LebihKecil, Nilai::Angka(b)) => Ok(Nilai::Logika(a < b)),
                    (Nilai::Angka(a), OperatorBiner::SamaSama, Nilai::Angka(b)) => Ok(Nilai::Logika(a == b)),
                    (Nilai::Angka(a), OperatorBiner::TidakSama, Nilai::Angka(b)) => Ok(Nilai::Logika(a != b)),
                    (Nilai::Teks(a), OperatorBiner::Tambah, b) => Ok(Nilai::Teks(format!("{}{}", a, b))),
                    (a, OperatorBiner::Tambah, Nilai::Teks(b)) => Ok(Nilai::Teks(format!("{}{}", a, b))),
                    (Nilai::Teks(a), OperatorBiner::SamaSama, Nilai::Teks(b)) => Ok(Nilai::Logika(a == b)),
                    (Nilai::Teks(a), OperatorBiner::TidakSama, Nilai::Teks(b)) => Ok(Nilai::Logika(a != b)),
                    (Nilai::Logika(a), OperatorBiner::SamaSama, Nilai::Logika(b)) => Ok(Nilai::Logika(a == b)),
                    (Nilai::Logika(a), OperatorBiner::TidakSama, Nilai::Logika(b)) => Ok(Nilai::Logika(a != b)),
                    _ => Err("Galat Tipe: Operasi tidak didukung antar tipe data tersebut".to_string()),
                }
            }
        }
    }
}
