use crate::ast::{Ekspresi, OperatorBiner, Pernyataan};
use crate::galat::Galat;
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
        self.tokens
            .get(self.posisi)
            .unwrap_or_else(|| self.tokens.last().unwrap())
    }

    fn intip_berikutnya(&self) -> &Token {
        self.tokens
            .get(self.posisi + 1)
            .unwrap_or_else(|| self.tokens.last().unwrap())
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

    pub fn urai_program(&mut self) -> Result<Vec<Pernyataan>, Galat> {
        let mut daftar_pernyataan = Vec::new();
        self.lewati_baris_baru();

        while self.intip().jenis != JenisToken::AkhirFile {
            daftar_pernyataan.push(self.urai_pernyataan()?);
            self.lewati_baris_baru();
        }

        Ok(daftar_pernyataan)
    }

    fn urai_pernyataan(&mut self) -> Result<Pernyataan, Galat> {
        match &self.intip().jenis {
            JenisToken::Impor => {
                self.maju();
                let tok = self.maju();
                if let JenisToken::Teks(nama_modul) = tok.jenis {
                    Ok(Pernyataan::Impor(nama_modul))
                } else {
                    Err(Galat::sintaks(
                        "Setelah 'impor' harus nama modul dalam tanda kutip (misal \"svara:http\")",
                        tok.baris,
                        tok.kolom,
                    ))
                }
            }
            JenisToken::Tetap => {
                self.maju();
                let nama = self.ambil_identitas("Setelah 'tetap' harus nama variabel")?;
                self.harapkan(
                    JenisToken::SamaDengan,
                    "Diharapkan tanda '=' setelah nama variabel",
                )?;
                let nilai = self.urai_ekspresi()?;
                Ok(Pernyataan::DeklarasiTetap { nama, nilai })
            }
            JenisToken::Variabel => {
                self.maju();
                let nama = self.ambil_identitas("Setelah 'variabel' harus nama variabel")?;
                self.harapkan(
                    JenisToken::SamaDengan,
                    "Diharapkan tanda '=' setelah nama variabel",
                )?;
                let nilai = self.urai_ekspresi()?;
                Ok(Pernyataan::DeklarasiVariabel { nama, nilai })
            }
            JenisToken::Jika => {
                self.maju();
                let kondisi = self.urai_ekspresi()?;
                let blok_jika = self.urai_blok()?;
                self.lewati_baris_baru();

                let blok_selainnya = if self.intip().jenis == JenisToken::Selainnya {
                    self.maju();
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
            JenisToken::Ulang => {
                self.maju();
                let kondisi = self.urai_ekspresi()?;
                let blok = self.urai_blok()?;
                Ok(Pernyataan::Ulang { kondisi, blok })
            }
            JenisToken::Fungsi => {
                self.maju();
                let nama = self.ambil_identitas("Diharapkan nama fungsi setelah 'fungsi'")?;
                self.harapkan(JenisToken::KurungBuka, "Diharapkan '(' setelah nama fungsi")?;

                let mut parameter = Vec::new();
                if self.intip().jenis != JenisToken::KurungTutup {
                    loop {
                        parameter.push(self.ambil_identitas("Nama parameter fungsi tidak valid")?);
                        if self.intip().jenis == JenisToken::Koma {
                            self.maju();
                        } else {
                            break;
                        }
                    }
                }
                self.harapkan(
                    JenisToken::KurungTutup,
                    "Diharapkan ')' setelah daftar parameter",
                )?;
                let blok = self.urai_blok()?;

                Ok(Pernyataan::DeklarasiFungsi {
                    nama,
                    parameter,
                    blok,
                })
            }
            JenisToken::Kembali => {
                self.maju();
                if matches!(
                    self.intip().jenis,
                    JenisToken::AkhirBaris | JenisToken::KurawalTutup | JenisToken::AkhirFile
                ) {
                    Ok(Pernyataan::Kembali(None))
                } else {
                    let nilai = self.urai_ekspresi()?;
                    Ok(Pernyataan::Kembali(Some(nilai)))
                }
            }
            JenisToken::Identitas(_) => {
                if self.intip_berikutnya().jenis == JenisToken::KurungBuka {
                    let expr = self.urai_ekspresi()?;
                    Ok(Pernyataan::EkspresiPernyataan(expr))
                } else {
                    let nama = self.ambil_identitas("Nama variabel tidak valid")?;
                    self.harapkan(
                        JenisToken::SamaDengan,
                        "Perintah tidak dikenal atau kurang '='",
                    )?;
                    let nilai = self.urai_ekspresi()?;
                    Ok(Pernyataan::UbahVariabel { nama, nilai })
                }
            }
            _ => Err(Galat::sintaks(
                format!("Pernyataan tidak terduga '{:?}'", self.intip().jenis),
                self.intip().baris,
                self.intip().kolom,
            )),
        }
    }

    fn urai_blok(&mut self) -> Result<Vec<Pernyataan>, Galat> {
        self.lewati_baris_baru();
        self.harapkan(JenisToken::KurawalBuka, "Diharapkan '{' untuk membuka blok")?;
        self.lewati_baris_baru();

        let mut isi_blok = Vec::new();
        while self.intip().jenis != JenisToken::KurawalTutup
            && self.intip().jenis != JenisToken::AkhirFile
        {
            isi_blok.push(self.urai_pernyataan()?);
            self.lewati_baris_baru();
        }

        self.harapkan(
            JenisToken::KurawalTutup,
            "Diharapkan '}' untuk menutup blok",
        )?;
        Ok(isi_blok)
    }

    fn urai_ekspresi(&mut self) -> Result<Ekspresi, Galat> {
        self.urai_perbandingan()
    }

    fn urai_perbandingan(&mut self) -> Result<Ekspresi, Galat> {
        let mut kiri = self.urai_penjumlahan()?;

        while matches!(
            self.intip().jenis,
            JenisToken::SamaSama
                | JenisToken::TidakSama
                | JenisToken::LebihBesar
                | JenisToken::LebihKecil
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

    fn urai_penjumlahan(&mut self) -> Result<Ekspresi, Galat> {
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

    fn urai_perkalian(&mut self) -> Result<Ekspresi, Galat> {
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

    fn urai_primer(&mut self) -> Result<Ekspresi, Galat> {
        let tok = self.maju();
        match tok.jenis {
            JenisToken::Angka(n) => Ok(Ekspresi::Angka(n)),
            JenisToken::Teks(s) => Ok(Ekspresi::Teks(s)),
            JenisToken::Benar => Ok(Ekspresi::Logika(true)),
            JenisToken::Salah => Ok(Ekspresi::Logika(false)),
            JenisToken::Identitas(nama) => {
                if self.intip().jenis == JenisToken::KurungBuka {
                    self.maju();
                    let mut argumen = Vec::new();
                    if self.intip().jenis != JenisToken::KurungTutup {
                        loop {
                            argumen.push(self.urai_ekspresi()?);
                            if self.intip().jenis == JenisToken::Koma {
                                self.maju();
                            } else {
                                break;
                            }
                        }
                    }
                    self.harapkan(
                        JenisToken::KurungTutup,
                        "Diharapkan ')' penutup argumen fungsi",
                    )?;
                    Ok(Ekspresi::PanggilFungsi { nama, argumen })
                } else {
                    Ok(Ekspresi::Identitas(nama))
                }
            }
            JenisToken::Kurang => {
                let operand = self.urai_primer()?;
                Ok(Ekspresi::Negasi(Box::new(operand)))
            }
            JenisToken::Tambah => self.urai_primer(),
            JenisToken::KurungBuka => {
                let expr = self.urai_ekspresi()?;
                self.harapkan(JenisToken::KurungTutup, "Diharapkan ')' penutup ekspresi")?;
                Ok(expr)
            }
            _ => Err(Galat::sintaks(
                format!("Ekspresi tidak valid '{:?}'", tok.jenis),
                tok.baris,
                tok.kolom,
            )),
        }
    }

    fn ambil_identitas(&mut self, pesan_error: &str) -> Result<String, Galat> {
        let tok = self.maju();
        if let JenisToken::Identitas(nama) = tok.jenis {
            Ok(nama)
        } else {
            Err(Galat::sintaks(pesan_error, tok.baris, tok.kolom))
        }
    }

    fn harapkan(&mut self, target: JenisToken, pesan_error: &str) -> Result<(), Galat> {
        let tok = self.maju();
        if tok.jenis == target {
            Ok(())
        } else {
            Err(Galat::sintaks(pesan_error, tok.baris, tok.kolom))
        }
    }
}
