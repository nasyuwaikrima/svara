use crate::ast::{Ekspresi, OperatorBiner, Pernyataan};
use crate::token::{JenisToken, Token};

pub struct Parser {
    tokens: Vec<Token>,
    posisi: usize,
}

impl Parser {
    pub fn baru(tokens: Vec<Token>) -> Self {
        Self { tokens, posisi: 0 }
    }

    fn intip(&self) -> &Token {
        self.tokens.get(self.posisi).unwrap_or_else(|| self.tokens.last().unwrap())
    }

    fn maju(&mut self) -> Token {
        let tok = self.intip().clone();
        if self.posisi < self.tokens.len() - 1 {
            self.posisi += 1;
        }
        tok
    }

    fn lewati_baris_baru(&mut self) {
        while self.intip().jenis == JenisToken::AkhirBaris {
            self.maju();
        }
    }

    pub fn urai_program(&mut self) -> Result<Vec<Pernyataan>, String> {
        let mut daftar_pernyataan = Vec::new();
        self.lewati_baris_baru();

        while self.intip().jenis != JenisToken::AkhirFile {
            daftar_pernyataan.push(self.urai_pernyataan()?);
            self.lewati_baris_baru();
        }

        Ok(daftar_pernyataan)
    }

    fn urai_pernyataan(&mut self) -> Result<Pernyataan, String> {
        match &self.intip().jenis {
            JenisToken::Tetap => {
                self.maju(); // lewati 'tetap'
                let nama = self.ambil_identitas("Setelah 'tetap' harus nama variabel")?;
                self.harapkan(JenisToken::SamaDengan, "Diharapkan tanda '=' setelah nama variabel")?;
                let nilai = self.urai_ekspresi()?;
                Ok(Pernyataan::DeklarasiTetap { nama, nilai })
            }
            JenisToken::Variabel => {
                self.maju(); // lewati 'variabel'
                let nama = self.ambil_identitas("Setelah 'variabel' harus nama variabel")?;
                self.harapkan(JenisToken::SamaDengan, "Diharapkan tanda '=' setelah nama variabel")?;
                let nilai = self.urai_ekspresi()?;
                Ok(Pernyataan::DeklarasiVariabel { nama, nilai })
            }
            JenisToken::Jika => {
                self.maju(); // lewati 'jika'
                let kondisi = self.urai_ekspresi()?;
                let blok_jika = self.urai_blok()?;
                self.lewati_baris_baru();

                let blok_selainnya = if self.intip().jenis == JenisToken::Selainnya {
                    self.maju(); // lewati 'selainnya'
                    Some(self.urai_blok()?)
                } else {
                    None
                };

                Ok(Pernyataan::Jika {
                    kondisi,
                    blok_jika,
                    blok_selainnya,
                })
            }
            JenisToken::Identitas(nama) if nama == "cetak" => {
                self.maju(); // lewati 'cetak'
                self.harapkan(JenisToken::KurungBuka, "Diharapkan '(' setelah 'cetak'")?;
                let ekspresi = self.urai_ekspresi()?;
                self.harapkan(JenisToken::KurungTutup, "Diharapkan ')' setelah argumen 'cetak'")?;
                Ok(Pernyataan::Cetak(ekspresi))
            }
            JenisToken::Identitas(_) => {
                let nama = self.ambil_identitas("Nama variabel tidak valid")?;
                self.harapkan(JenisToken::SamaDengan, "Perintah tidak dikenal atau kurang '='")?;
                let nilai = self.urai_ekspresi()?;
                Ok(Pernyataan::UbahVariabel { nama, nilai })
            }
            _ => Err(format!(
                "Galat Sintaks di baris {}: Pernyataan tidak terduga '{:?}'",
                self.intip().baris,
                self.intip().jenis
            )),
        }
    }

    fn urai_blok(&mut self) -> Result<Vec<Pernyataan>, String> {
        self.lewati_baris_baru();
        self.harapkan(JenisToken::KurawalBuka, "Diharapkan '{' untuk membuka blok")?;
        self.lewati_baris_baru();

        let mut isi_blok = Vec::new();
        while self.intip().jenis != JenisToken::KurawalTutup && self.intip().jenis != JenisToken::AkhirFile {
            isi_blok.push(self.urai_pernyataan()?);
            self.lewati_baris_baru();
        }

        self.harapkan(JenisToken::KurawalTutup, "Diharapkan '}' untuk menutup blok")?;
        Ok(isi_blok)
    }

    // Tingkatan prioritas ekspresi: Perbandingan -> Tambah/Kurang -> Kali/Bagi -> Primer
    fn urai_ekspresi(&mut self) -> Result<Ekspresi, String> {
        self.urai_perbandingan()
    }

    fn urai_perbandingan(&mut self) -> Result<Ekspresi, String> {
        let mut kiri = self.urai_penjumlahan()?;

        while matches!(
            self.intip().jenis,
            JenisToken::SamaSama | JenisToken::TidakSama | JenisToken::LebihBesar | JenisToken::LebihKecil
        ) {
            let op = match self.maju().jenis {
                JenisToken::SamaSama => OperatorBiner::SamaSama,
                JenisToken::TidakSama => OperatorBiner::TidakSama,
                JenisToken::LebihBesar => OperatorBiner::LebihBesar,
                JenisToken::LebihKecil => OperatorBiner::LebihKecil,
                _ => unreachable!(),
            };
            let kanan = self.urai_penjumlahan()?;
            kiri = Ekspresi::OperasiBiner {
                kiri: Box::new(kiri),
                operator: op,
                kanan: Box::new(kanan),
            };
        }

        Ok(kiri)
    }

    fn urai_penjumlahan(&mut self) -> Result<Ekspresi, String> {
        let mut kiri = self.urai_perkalian()?;

        while matches!(self.intip().jenis, JenisToken::Tambah | JenisToken::Kurang) {
            let op = match self.maju().jenis {
                JenisToken::Tambah => OperatorBiner::Tambah,
                JenisToken::Kurang => OperatorBiner::Kurang,
                _ => unreachable!(),
            };
            let kanan = self.urai_perkalian()?;
            kiri = Ekspresi::OperasiBiner {
                kiri: Box::new(kiri),
                operator: op,
                kanan: Box::new(kanan),
            };
        }

        Ok(kiri)
    }

    fn urai_perkalian(&mut self) -> Result<Ekspresi, String> {
        let mut kiri = self.urai_primer()?;

        while matches!(self.intip().jenis, JenisToken::Kali | JenisToken::Bagi) {
            let op = match self.maju().jenis {
                JenisToken::Kali => OperatorBiner::Kali,
                JenisToken::Bagi => OperatorBiner::Bagi,
                _ => unreachable!(),
            };
            let kanan = self.urai_primer()?;
            kiri = Ekspresi::OperasiBiner {
                kiri: Box::new(kiri),
                operator: op,
                kanan: Box::new(kanan),
            };
        }

        Ok(kiri)
    }

    fn urai_primer(&mut self) -> Result<Ekspresi, String> {
        let tok = self.maju();
        match tok.jenis {
            JenisToken::Angka(n) => Ok(Ekspresi::Angka(n)),
            JenisToken::Teks(s) => Ok(Ekspresi::Teks(s)),
            JenisToken::Benar => Ok(Ekspresi::Logika(true)),
            JenisToken::Salah => Ok(Ekspresi::Logika(false)),
            JenisToken::Identitas(nama) => Ok(Ekspresi::Identitas(nama)),
            JenisToken::KurungBuka => {
                let expr = self.urai_ekspresi()?;
                self.harapkan(JenisToken::KurungTutup, "Diharapkan ')' penutup ekspresi")?;
                Ok(expr)
            }
            _ => Err(format!(
                "Galat Sintaks di baris {}: Ekspresi tidak valid '{:?}'",
                tok.baris, tok.jenis
            )),
        }
    }

    fn ambil_identitas(&mut self, pesan_error: &str) -> Result<String, String> {
        let tok = self.maju();
        if let JenisToken::Identitas(nama) = tok.jenis {
            Ok(nama)
        } else {
            Err(format!("Galat Sintaks di baris {}: {}", tok.baris, pesan_error))
        }
    }

    fn harapkan(&mut self, target: JenisToken, pesan_error: &str) -> Result<(), String> {
        let tok = self.maju();
        if tok.jenis == target {
            Ok(())
        } else {
            Err(format!("Galat Sintaks di baris {}: {}", tok.baris, pesan_error))
        }
    }
}
