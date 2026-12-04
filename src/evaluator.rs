use crate::ast::{Ekspresi, OperatorBiner, Pernyataan};
use std::collections::HashMap;
use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub enum Nilai {
    Angka(f64),
    Teks(String),
    Logika(bool),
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
        }
    }
}

struct EntriMemori {
    nilai: Nilai,
    konstan: bool,
}

pub struct Evaluator {
    memori: HashMap<String, EntriMemori>,
}

impl Evaluator {
    pub fn baru() -> Self {
        Self {
            memori: HashMap::new(),
        }
    }

    pub fn jalankan(&mut self, program: &[Pernyataan]) -> Result<(), String> {
        for pernyataan in program {
            self.eksekusi_pernyataan(pernyataan)?;
        }
        Ok(())
    }

    fn eksekusi_pernyataan(&mut self, pernyataan: &Pernyataan) -> Result<(), String> {
        match pernyataan {
            Pernyataan::DeklarasiTetap { nama, nilai } => {
                let hasil = self.evaluasi_ekspresi(nilai)?;
                self.memori.insert(
                    nama.clone(),
                    EntriMemori {
                        nilai: hasil,
                        konstan: true,
                    },
                );
            }
            Pernyataan::DeklarasiVariabel { nama, nilai } => {
                let hasil = self.evaluasi_ekspresi(nilai)?;
                self.memori.insert(
                    nama.clone(),
                    EntriMemori {
                        nilai: hasil,
                        konstan: false,
                    },
                );
            }
            Pernyataan::UbahVariabel { nama, nilai } => {
                let hasil = self.evaluasi_ekspresi(nilai)?;
                match self.memori.get_mut(nama) {
                    Some(entri) => {
                        if entri.konstan {
                            return Err(format!(
                                "Galat Memori: Tidak dapat mengubah nilai konstanta 'tetap {}'!",
                                nama
                            ));
                        }
                        entri.nilai = hasil;
                    }
                    None => {
                        return Err(format!(
                            "Galat Memori: Variabel '{}' belum dideklarasikan!",
                            nama
                        ));
                    }
                }
            }
            Pernyataan::Cetak(ekspresi) => {
                let hasil = self.evaluasi_ekspresi(ekspresi)?;
                println!("{}", hasil);
            }
            Pernyataan::Jika {
                kondisi,
                blok_jika,
                blok_selainnya,
            } => {
                let hasil_kondisi = self.evaluasi_ekspresi(kondisi)?;
                match hasil_kondisi {
                    Nilai::Logika(true) => self.jalankan(blok_jika)?,
                    Nilai::Logika(false) => {
                        if let Some(blok) = blok_selainnya {
                            self.jalankan(blok)?;
                        }
                    }
                    _ => {
                        return Err("Galat Tipe: Kondisi 'jika' harus bernilai benar/salah".to_string());
                    }
                }
            }
        }
        Ok(())
    }

    fn evaluasi_ekspresi(&self, ekspresi: &Ekspresi) -> Result<Nilai, String> {
        match ekspresi {
            Ekspresi::Angka(n) => Ok(Nilai::Angka(*n)),
            Ekspresi::Teks(s) => Ok(Nilai::Teks(s.clone())),
            Ekspresi::Logika(b) => Ok(Nilai::Logika(*b)),
            Ekspresi::Identitas(nama) => self
                .memori
                .get(nama)
                .map(|e| e.nilai.clone())
                .ok_or_else(|| format!("Galat Memori: Variabel '{}' tidak ditemukan!", nama)),
            Ekspresi::OperasiBiner { kiri, operator, kanan } => {
                let val_kiri = self.evaluasi_ekspresi(kiri)?;
                let val_kanan = self.evaluasi_ekspresi(kanan)?;

                match (val_kiri, operator, val_kanan) {
                    // Operasi Angka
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
                    // Perbandingan Angka
                    (Nilai::Angka(a), OperatorBiner::LebihBesar, Nilai::Angka(b)) => Ok(Nilai::Logika(a > b)),
                    (Nilai::Angka(a), OperatorBiner::LebihKecil, Nilai::Angka(b)) => Ok(Nilai::Logika(a < b)),
                    (Nilai::Angka(a), OperatorBiner::SamaSama, Nilai::Angka(b)) => Ok(Nilai::Logika(a == b)),
                    (Nilai::Angka(a), OperatorBiner::TidakSama, Nilai::Angka(b)) => Ok(Nilai::Logika(a != b)),
                    // Penggabungan Teks (String Concatenation)
                    (Nilai::Teks(a), OperatorBiner::Tambah, b) => Ok(Nilai::Teks(format!("{}{}", a, b))),
                    (a, OperatorBiner::Tambah, Nilai::Teks(b)) => Ok(Nilai::Teks(format!("{}{}", a, b))),
                    // Perbandingan Teks & Logika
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
