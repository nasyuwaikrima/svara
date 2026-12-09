use crate::bahasa::ast::{
    AnotasiTipe, Ekspresi, KasusPilih, OperatorBiner, Parameter, Pernyataan,
};
use crate::bahasa::token::{JenisToken, Token};
use crate::diagnostik::Galat;
use std::collections::HashSet;

pub struct Parser {
    tokens: Vec<Token>,
    posisi: usize,
    /// Nama `struct` yang sudah terlihat. Dipakai untuk membedakan literal
    /// `Titik { ... }` dari blok setelah kondisi `jika`.
    struktur: HashSet<String>,
}

impl Parser {
    pub fn baru(tokens: Vec<Token>) -> Self {
        Self {
            tokens,
            posisi: 0,
            struktur: HashSet::new(),
        }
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
            JenisToken::Struktur => {
                self.maju();
                let nama = self.ambil_identitas("Diharapkan nama setelah 'struct'")?;
                self.harapkan(
                    JenisToken::KurawalBuka,
                    "Diharapkan '{' setelah nama struct",
                )?;
                self.lewati_baris_baru();

                let mut bidang = Vec::new();
                while self.intip().jenis != JenisToken::KurawalTutup
                    && self.intip().jenis != JenisToken::AkhirFile
                {
                    let nama_bidang =
                        self.ambil_identitas("Diharapkan nama bidang struct")?;
                    self.harapkan(
                        JenisToken::TitikDua,
                        "Diharapkan ':' setelah nama bidang struct",
                    )?;
                    let tipe = self.urai_anotasi_tipe()?;
                    bidang.push((nama_bidang, tipe));

                    // Bidang boleh dipisahkan koma atau baris baru.
                    if self.intip().jenis == JenisToken::Koma {
                        self.maju();
                    }
                    self.lewati_baris_baru();
                }
                self.harapkan(
                    JenisToken::KurawalTutup,
                    "Diharapkan '}' untuk menutup struct",
                )?;

                self.struktur.insert(nama.clone());
                Ok(Pernyataan::DeklarasiStruktur { nama, bidang })
            }
            JenisToken::Tetap => {
                self.maju();
                let nama = self.ambil_identitas("Setelah 'tetap' harus nama variabel")?;
                let tipe = self.urai_anotasi_tipe_opsional()?;
                self.harapkan(
                    JenisToken::SamaDengan,
                    "Diharapkan tanda '=' setelah nama variabel",
                )?;
                let nilai = self.urai_ekspresi()?;
                Ok(Pernyataan::DeklarasiTetap { nama, tipe, nilai })
            }
            JenisToken::Variabel => {
                self.maju();
                let nama = self.ambil_identitas("Setelah 'variabel' harus nama variabel")?;
                let tipe = self.urai_anotasi_tipe_opsional()?;
                self.harapkan(
                    JenisToken::SamaDengan,
                    "Diharapkan tanda '=' setelah nama variabel",
                )?;
                let nilai = self.urai_ekspresi()?;
                Ok(Pernyataan::DeklarasiVariabel { nama, tipe, nilai })
            }
            JenisToken::Jika => {
                self.maju();
                let kondisi = self.urai_ekspresi()?;
                let blok_jika = self.urai_blok()?;
                self.lewati_baris_baru();

                let blok_selainnya = if self.intip().jenis == JenisToken::Selainnya {
                    self.maju();
                    self.lewati_baris_baru();
                    if self.intip().jenis == JenisToken::Jika {
                        Some(vec![self.urai_pernyataan()?])
                    } else {
                        Some(self.urai_blok()?)
                    }
                } else {
                    None
                };

                Ok(Pernyataan::Jika {
                    kondisi,
                    blok_jika,
                    blok_selainnya,
                })
            }
            JenisToken::Pilih => self.urai_pilih(),
            JenisToken::Ulang => {
                self.maju();
                let kondisi = self.urai_ekspresi()?;
                let blok = self.urai_blok()?;
                Ok(Pernyataan::Ulang { kondisi, blok })
            }
            JenisToken::Untuk => self.urai_untuk(),
            JenisToken::Hentikan => {
                self.maju();
                Ok(Pernyataan::Hentikan)
            }
            JenisToken::Lanjut => {
                self.maju();
                Ok(Pernyataan::Lanjut)
            }
            JenisToken::Coba => {
                self.maju();
                let blok = self.urai_blok()?;
                self.lewati_baris_baru();

                let (nama_galat, blok_tangkap) = if self.intip().jenis == JenisToken::Tangkap {
                    self.maju();
                    let nama_galat =
                        self.ambil_identitas("Diharapkan nama variabel setelah 'tangkap'")?;
                    let blok_tangkap = self.urai_blok()?;
                    (Some(nama_galat), Some(blok_tangkap))
                } else {
                    (None, None)
                };

                self.lewati_baris_baru();
                let blok_akhirnya = if self.intip().jenis == JenisToken::Akhirnya {
                    self.maju();
                    Some(self.urai_blok()?)
                } else {
                    None
                };

                if blok_tangkap.is_none() && blok_akhirnya.is_none() {
                    return Err(Galat::sintaks(
                        "Blok 'coba' harus diikuti 'tangkap' atau 'akhirnya'",
                        self.intip().baris,
                        self.intip().kolom,
                    ));
                }

                Ok(Pernyataan::Coba {
                    blok,
                    nama_galat,
                    blok_tangkap,
                    blok_akhirnya,
                })
            }
            JenisToken::Lempar => {
                self.maju();
                let nilai = self.urai_ekspresi()?;
                Ok(Pernyataan::Lempar(nilai))
            }
            JenisToken::Uji => {
                self.maju();
                let tok = self.maju();
                let nama = match tok.jenis {
                    JenisToken::Teks(nama) => nama,
                    _ => {
                        return Err(Galat::sintaks(
                            "Diharapkan nama uji berupa teks, misalnya uji \"nama\" { ... }",
                            tok.baris,
                            tok.kolom,
                        ));
                    }
                };
                let blok = self.urai_blok()?;
                Ok(Pernyataan::Uji { nama, blok })
            }
            JenisToken::Fungsi => {
                self.maju();
                let nama = self.ambil_identitas("Diharapkan nama fungsi setelah 'fungsi'")?;
                self.harapkan(JenisToken::KurungBuka, "Diharapkan '(' setelah nama fungsi")?;

                let parameter = self.urai_daftar_parameter()?;
                self.harapkan(
                    JenisToken::KurungTutup,
                    "Diharapkan ')' setelah daftar parameter",
                )?;
                let tipe_kembali = if self.intip().jenis == JenisToken::Panah {
                    self.maju();
                    Some(self.urai_anotasi_tipe()?)
                } else {
                    None
                };
                let blok = self.urai_blok()?;

                Ok(Pernyataan::DeklarasiFungsi {
                    nama,
                    parameter,
                    tipe_kembali,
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
            _ => self.urai_pernyataan_ekspresi(),
        }
    }

    /// Mengurai pernyataan yang diawali ekspresi, termasuk penugasan
    /// (`x = ...`, `x += ...`, dan nanti penugasan indeks).
    fn urai_pernyataan_ekspresi(&mut self) -> Result<Pernyataan, Galat> {
        let target = self.urai_ekspresi()?;

        let operator = match self.intip().jenis {
            JenisToken::SamaDengan => None,
            JenisToken::TambahSama => Some(OperatorBiner::Tambah),
            JenisToken::KurangSama => Some(OperatorBiner::Kurang),
            JenisToken::KaliSama => Some(OperatorBiner::Kali),
            JenisToken::BagiSama => Some(OperatorBiner::Bagi),
            JenisToken::ModuloSama => Some(OperatorBiner::Modulo),
            JenisToken::PangkatSama => Some(OperatorBiner::Pangkat),
            _ => return Ok(Pernyataan::Ekspresi(target)),
        };
        let tok = self.maju();
        let nilai = self.urai_ekspresi()?;

        match target {
            Ekspresi::Identitas(nama) => {
                let nilai = if let Some(op) = operator {
                    Ekspresi::OperasiBiner {
                        kiri: Box::new(Ekspresi::Identitas(nama.clone())),
                        operator: op,
                        kanan: Box::new(nilai),
                    }
                } else {
                    nilai
                };
                Ok(Pernyataan::UbahVariabel { nama, nilai })
            }
            Ekspresi::Indeks { objek, indeks } => {
                let nilai = if let Some(op) = operator {
                    let target = Ekspresi::Indeks {
                        objek: objek.clone(),
                        indeks: indeks.clone(),
                    };
                    Ekspresi::OperasiBiner {
                        kiri: Box::new(target),
                        operator: op,
                        kanan: Box::new(nilai),
                    }
                } else {
                    nilai
                };
                Ok(Pernyataan::UbahIndeks {
                    objek: *objek,
                    indeks: *indeks,
                    nilai,
                })
            }
            Ekspresi::Deref(penunjuk) => {
                let nilai = if let Some(op) = operator {
                    let target = Ekspresi::Deref(penunjuk.clone());
                    Ekspresi::OperasiBiner {
                        kiri: Box::new(target),
                        operator: op,
                        kanan: Box::new(nilai),
                    }
                } else {
                    nilai
                };
                Ok(Pernyataan::UbahDeref {
                    penunjuk: *penunjuk,
                    nilai,
                })
            }
            _ => Err(Galat::sintaks(
                "Target penugasan harus berupa variabel atau indeks",
                tok.baris,
                tok.kolom,
            )),
        }
    }

    fn urai_untuk(&mut self) -> Result<Pernyataan, Galat> {
        self.maju(); // lewati 'untuk'

        // Bentuk: untuk nama dalam iterable { ... }
        // atau:   untuk indeks, nama dalam iterable { ... }
        if let JenisToken::Identitas(nama) = &self.intip().jenis {
            let nama = nama.clone();
            let ada_indeks = self.intip_berikutnya().jenis == JenisToken::Koma
                && matches!(
                    self.tokens.get(self.posisi + 2).map(|tok| &tok.jenis),
                    Some(JenisToken::Identitas(_))
                )
                && self
                    .tokens
                    .get(self.posisi + 3)
                    .is_some_and(|tok| tok.jenis == JenisToken::Dalam);

            if ada_indeks {
                self.maju(); // indeks
                let nama_indeks = nama;
                self.maju(); // koma
                let nama = self.ambil_identitas("Diharapkan nama item setelah koma")?;
                self.maju(); // dalam
                let iterable = self.urai_ekspresi()?;
                let blok = self.urai_blok()?;
                return Ok(Pernyataan::UntukDalam {
                    nama,
                    nama_indeks: Some(nama_indeks),
                    iterable,
                    blok,
                });
            }

            if self.intip_berikutnya().jenis == JenisToken::Dalam {
                self.maju(); // nama
                self.maju(); // dalam
                let iterable = self.urai_ekspresi()?;
                let blok = self.urai_blok()?;
                return Ok(Pernyataan::UntukDalam {
                    nama,
                    nama_indeks: None,
                    iterable,
                    blok,
                });
            }
        }

        // Bentuk C-style: untuk inisialisasi; kondisi; langkah { ... }
        self.lewati_baris_baru();
        let inisialisasi = if self.intip().jenis == JenisToken::TitikKoma {
            None
        } else {
            Some(Box::new(self.urai_pernyataan()?))
        };
        self.lewati_baris_baru();
        self.harapkan(
            JenisToken::TitikKoma,
            "Diharapkan ';' setelah inisialisasi 'untuk'",
        )?;
        self.lewati_baris_baru();

        let kondisi = if self.intip().jenis == JenisToken::TitikKoma {
            None
        } else {
            Some(self.urai_ekspresi()?)
        };
        self.lewati_baris_baru();
        self.harapkan(
            JenisToken::TitikKoma,
            "Diharapkan ';' setelah kondisi 'untuk'",
        )?;
        self.lewati_baris_baru();

        let langkah = if self.intip().jenis == JenisToken::KurawalBuka {
            None
        } else {
            Some(Box::new(self.urai_pernyataan()?))
        };
        let blok = self.urai_blok()?;

        Ok(Pernyataan::Untuk {
            inisialisasi,
            kondisi,
            langkah,
            blok,
        })
    }

    fn urai_pilih(&mut self) -> Result<Pernyataan, Galat> {
        self.maju(); // pilih
        let nilai = self.urai_ekspresi()?;
        self.harapkan(
            JenisToken::KurawalBuka,
            "Diharapkan '{' setelah nilai 'pilih'",
        )?;
        self.lewati_baris_baru();

        let mut kasus = Vec::new();
        let mut bawaan = None;

        while self.intip().jenis != JenisToken::KurawalTutup
            && self.intip().jenis != JenisToken::AkhirFile
        {
            match self.intip().jenis {
                JenisToken::Kasus => {
                    if bawaan.is_some() {
                        return Err(Galat::sintaks(
                            "'kasus' tidak boleh ditulis setelah 'selainnya' pada 'pilih'",
                            self.intip().baris,
                            self.intip().kolom,
                        ));
                    }
                    self.maju();
                    let mut pola = Vec::new();
                    loop {
                        pola.push(self.urai_ekspresi()?);
                        if self.intip().jenis == JenisToken::Koma {
                            self.maju();
                        } else {
                            break;
                        }
                    }
                    let blok = self.urai_blok()?;
                    kasus.push(KasusPilih { pola, blok });
                }
                JenisToken::Selainnya => {
                    if bawaan.is_some() {
                        return Err(Galat::sintaks(
                            "'pilih' hanya boleh punya satu 'selainnya'",
                            self.intip().baris,
                            self.intip().kolom,
                        ));
                    }
                    self.maju();
                    bawaan = Some(self.urai_blok()?);
                }
                _ => {
                    return Err(Galat::sintaks(
                        "Di dalam 'pilih' hanya boleh ada 'kasus' atau 'selainnya'",
                        self.intip().baris,
                        self.intip().kolom,
                    ));
                }
            }
            self.lewati_baris_baru();
        }

        self.harapkan(
            JenisToken::KurawalTutup,
            "Diharapkan '}' untuk menutup 'pilih'",
        )?;
        Ok(Pernyataan::Pilih {
            nilai,
            kasus,
            bawaan,
        })
    }

    /// Urai `: Tipe` bila ada. Mengembalikan `None` bila token berikutnya
    /// bukan titik dua, sehingga sintaks M1 tanpa anotasi tetap didukung.
    fn urai_anotasi_tipe_opsional(&mut self) -> Result<Option<AnotasiTipe>, Galat> {
        if self.intip().jenis == JenisToken::TitikDua {
            self.maju();
            Ok(Some(self.urai_anotasi_tipe()?))
        } else {
            Ok(None)
        }
    }

    /// Urai anotasi tipe Core: `i64`, `u8`, `bool`, `Titik`, `*T`, `[N]T`.
    fn urai_anotasi_tipe(&mut self) -> Result<AnotasiTipe, Galat> {
        match self.intip().jenis {
            JenisToken::Kali => {
                self.maju();
                let dalam = self.urai_anotasi_tipe()?;
                Ok(AnotasiTipe::Penunjuk(Box::new(dalam)))
            }
            JenisToken::KurungSikuBuka => {
                self.maju();
                let tok = self.maju();
                let panjang = match tok.jenis {
                    JenisToken::Angka(nilai)
                        if nilai.is_finite()
                            && nilai.fract() == 0.0
                            && nilai >= 0.0
                            && nilai <= 1_000_000.0 =>
                    {
                        nilai as usize
                    }
                    _ => {
                        return Err(Galat::sintaks(
                            "Panjang array harus bilangan bulat non-negatif",
                            tok.baris,
                            tok.kolom,
                        ));
                    }
                };
                self.harapkan(
                    JenisToken::KurungSikuTutup,
                    "Diharapkan ']' setelah panjang array",
                )?;
                let elemen = self.urai_anotasi_tipe()?;
                Ok(AnotasiTipe::Array(panjang, Box::new(elemen)))
            }
            JenisToken::Kosong => {
                self.maju();
                Ok(AnotasiTipe::Nama("kosong".to_string()))
            }
            JenisToken::Identitas(_) => {
                let tok = self.maju();
                if let JenisToken::Identitas(nama) = tok.jenis {
                    Ok(AnotasiTipe::Nama(nama))
                } else {
                    unreachable!("token sudah diperiksa identitas")
                }
            }
            _ => Err(Galat::sintaks(
                "Diharapkan anotasi tipe (misalnya i64, u8, *Titik, atau [64]u8)",
                self.intip().baris,
                self.intip().kolom,
            )),
        }
    }

    /// Urai daftar parameter fungsi, termasuk tipe dan nilai bawaan opsional
    /// serta koma penutup. Contoh: `fungsi sapa(nama: teks, salam = "Halo")`.
    fn urai_daftar_parameter(&mut self) -> Result<Vec<Parameter>, Galat> {
        let mut parameter = Vec::new();
        self.lewati_baris_baru();

        if self.intip().jenis == JenisToken::KurungTutup {
            return Ok(parameter);
        }

        loop {
            let nama = self.ambil_identitas("Nama parameter fungsi tidak valid")?;
            let tipe = self.urai_anotasi_tipe_opsional()?;
            let bawaan = if self.intip().jenis == JenisToken::SamaDengan {
                self.maju();
                self.lewati_baris_baru();
                Some(self.urai_ekspresi()?)
            } else {
                None
            };
            parameter.push(Parameter {
                nama,
                tipe,
                bawaan,
            });
            self.lewati_baris_baru();

            if self.intip().jenis == JenisToken::Koma {
                self.maju();
                self.lewati_baris_baru();
                if self.intip().jenis == JenisToken::KurungTutup {
                    break;
                }
            } else {
                break;
            }
        }

        Ok(parameter)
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
        let mut kondisi = self.urai_atau()?;

        while self.intip().jenis == JenisToken::GabungKosong {
            self.maju();
            let kanan = self.urai_atau()?;
            kondisi = Ekspresi::OperasiBiner {
                kiri: Box::new(kondisi),
                operator: OperatorBiner::GabungKosong,
                kanan: Box::new(kanan),
            };
        }

        if self.intip().jenis == JenisToken::Tanya {
            self.maju();
            let jika_benar = self.urai_ekspresi()?;
            self.harapkan(
                JenisToken::TitikDua,
                "Diharapkan ':' pada ekspresi kondisional",
            )?;
            let jika_salah = self.urai_ekspresi()?;
            return Ok(Ekspresi::Kondisional {
                kondisi: Box::new(kondisi),
                jika_benar: Box::new(jika_benar),
                jika_salah: Box::new(jika_salah),
            });
        }

        Ok(kondisi)
    }

    fn urai_atau(&mut self) -> Result<Ekspresi, Galat> {
        let mut kiri = self.urai_dan()?;

        while self.intip().jenis == JenisToken::Atau {
            self.maju();
            let kanan = self.urai_dan()?;
            kiri = Ekspresi::OperasiBiner {
                kiri: Box::new(kiri),
                operator: OperatorBiner::Atau,
                kanan: Box::new(kanan),
            };
        }

        Ok(kiri)
    }

    fn urai_dan(&mut self) -> Result<Ekspresi, Galat> {
        let mut kiri = self.urai_bit_atau()?;

        while self.intip().jenis == JenisToken::Dan {
            self.maju();
            let kanan = self.urai_bit_atau()?;
            kiri = Ekspresi::OperasiBiner {
                kiri: Box::new(kiri),
                operator: OperatorBiner::Dan,
                kanan: Box::new(kanan),
            };
        }

        Ok(kiri)
    }

    fn urai_bit_atau(&mut self) -> Result<Ekspresi, Galat> {
        let mut kiri = self.urai_bit_xor()?;

        while self.intip().jenis == JenisToken::Pipa {
            self.maju();
            let kanan = self.urai_bit_xor()?;
            kiri = Ekspresi::OperasiBiner {
                kiri: Box::new(kiri),
                operator: OperatorBiner::BitAtau,
                kanan: Box::new(kanan),
            };
        }

        Ok(kiri)
    }

    fn urai_bit_xor(&mut self) -> Result<Ekspresi, Galat> {
        let mut kiri = self.urai_bit_dan()?;

        while self.intip().jenis == JenisToken::Karet {
            self.maju();
            let kanan = self.urai_bit_dan()?;
            kiri = Ekspresi::OperasiBiner {
                kiri: Box::new(kiri),
                operator: OperatorBiner::BitXor,
                kanan: Box::new(kanan),
            };
        }

        Ok(kiri)
    }

    fn urai_bit_dan(&mut self) -> Result<Ekspresi, Galat> {
        let mut kiri = self.urai_perbandingan()?;

        while self.intip().jenis == JenisToken::Ampersand {
            self.maju();
            let kanan = self.urai_perbandingan()?;
            kiri = Ekspresi::OperasiBiner {
                kiri: Box::new(kiri),
                operator: OperatorBiner::BitDan,
                kanan: Box::new(kanan),
            };
        }

        Ok(kiri)
    }

    fn urai_perbandingan(&mut self) -> Result<Ekspresi, Galat> {
        let mut kiri = self.urai_geser()?;

        loop {
            let op = match self.intip().jenis {
                JenisToken::SamaSama => OperatorBiner::SamaSama,
                JenisToken::TidakSama => OperatorBiner::TidakSama,
                JenisToken::LebihBesar => OperatorBiner::LebihBesar,
                JenisToken::LebihKecil => OperatorBiner::LebihKecil,
                JenisToken::LebihBesarSama => OperatorBiner::LebihBesarSama,
                JenisToken::LebihKecilSama => OperatorBiner::LebihKecilSama,
                _ => break,
            };
            self.maju();
            let kanan = self.urai_geser()?;
            kiri = Ekspresi::OperasiBiner {
                kiri: Box::new(kiri),
                operator: op,
                kanan: Box::new(kanan),
            };
        }

        Ok(kiri)
    }

    fn urai_geser(&mut self) -> Result<Ekspresi, Galat> {
        let mut kiri = self.urai_penjumlahan()?;

        loop {
            let op = match self.intip().jenis {
                JenisToken::GeserKiri => OperatorBiner::GeserKiri,
                JenisToken::GeserKanan => OperatorBiner::GeserKanan,
                _ => break,
            };
            self.maju();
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
        let mut kiri = self.urai_unary()?;

        while matches!(
            self.intip().jenis,
            JenisToken::Kali | JenisToken::Bagi | JenisToken::Modulo
        ) {
            let op = match self.maju().jenis {
                JenisToken::Kali => OperatorBiner::Kali,
                JenisToken::Bagi => OperatorBiner::Bagi,
                JenisToken::Modulo => OperatorBiner::Modulo,
                _ => unreachable!(),
            };
            let kanan = self.urai_unary()?;
            kiri = Ekspresi::OperasiBiner {
                kiri: Box::new(kiri),
                operator: op,
                kanan: Box::new(kanan),
            };
        }

        Ok(kiri)
    }

    fn urai_unary(&mut self) -> Result<Ekspresi, Galat> {
        match &self.intip().jenis {
            JenisToken::Kurang => {
                self.maju();
                let operand = self.urai_unary()?;
                Ok(Ekspresi::Negasi(Box::new(operand)))
            }
            JenisToken::Tambah => {
                self.maju();
                self.urai_unary()
            }
            JenisToken::Tidak => {
                self.maju();
                let operand = self.urai_unary()?;
                Ok(Ekspresi::Tidak(Box::new(operand)))
            }
            JenisToken::Tilde => {
                self.maju();
                let operand = self.urai_unary()?;
                Ok(Ekspresi::BitTidak(Box::new(operand)))
            }
            JenisToken::Ampersand => {
                self.maju();
                let operand = self.urai_unary()?;
                Ok(Ekspresi::Alamat(Box::new(operand)))
            }
            JenisToken::Kali => {
                self.maju();
                let operand = self.urai_unary()?;
                Ok(Ekspresi::Deref(Box::new(operand)))
            }
            _ => self.urai_pangkat(),
        }
    }

    /// Operator pangkat bersifat asosiatif kanan dan mengikat lebih kuat
    /// daripada operator unary, sehingga `-2 ** 2` berarti `-(2 ** 2)`.
    fn urai_pangkat(&mut self) -> Result<Ekspresi, Galat> {
        let kiri = self.urai_postfix()?;

        if self.intip().jenis == JenisToken::Pangkat {
            self.maju();
            let kanan = self.urai_unary()?;
            return Ok(Ekspresi::OperasiBiner {
                kiri: Box::new(kiri),
                operator: OperatorBiner::Pangkat,
                kanan: Box::new(kanan),
            });
        }

        Ok(kiri)
    }

    fn urai_postfix(&mut self) -> Result<Ekspresi, Galat> {
        let mut expr = self.urai_primer()?;

        loop {
            match self.intip().jenis {
                JenisToken::KurungSikuBuka => {
                    self.maju();
                    let indeks = self.urai_ekspresi()?;
                    self.harapkan(JenisToken::KurungSikuTutup, "Diharapkan ']' penutup indeks")?;
                    expr = Ekspresi::Indeks {
                        objek: Box::new(expr),
                        indeks: Box::new(indeks),
                    };
                }
                JenisToken::Titik => {
                    self.maju();
                    let nama = self.ambil_identitas("Diharapkan nama properti setelah '.'")?;
                    expr = Ekspresi::Indeks {
                        objek: Box::new(expr),
                        indeks: Box::new(Ekspresi::Teks(nama)),
                    };
                }
                _ => break,
            }
        }

        Ok(expr)
    }

    fn urai_primer(&mut self) -> Result<Ekspresi, Galat> {
        let tok = self.maju();
        match tok.jenis {
            JenisToken::Angka(n) => Ok(Ekspresi::Angka(n)),
            JenisToken::Teks(s) => Ok(Ekspresi::Teks(s)),
            JenisToken::Benar => Ok(Ekspresi::Logika(true)),
            JenisToken::Salah => Ok(Ekspresi::Logika(false)),
            JenisToken::Kosong => Ok(Ekspresi::Kosong),
            JenisToken::Fungsi => {
                self.harapkan(
                    JenisToken::KurungBuka,
                    "Diharapkan '(' setelah 'fungsi' anonim",
                )?;
                let parameter = self.urai_daftar_parameter()?;
                self.harapkan(
                    JenisToken::KurungTutup,
                    "Diharapkan ')' setelah daftar parameter",
                )?;
                let blok = self.urai_blok()?;
                Ok(Ekspresi::FungsiAnonim { parameter, blok })
            }
            JenisToken::KurungSikuBuka => self.urai_daftar(),
            JenisToken::KurawalBuka => self.urai_kamus(),
            JenisToken::Identitas(nama) => {
                if self.struktur.contains(&nama) && self.intip().jenis == JenisToken::KurawalBuka
                {
                    self.maju();
                    self.lewati_baris_baru();
                    let mut bidang = Vec::new();
                    while self.intip().jenis != JenisToken::KurawalTutup
                        && self.intip().jenis != JenisToken::AkhirFile
                    {
                        let nama_bidang =
                            self.ambil_identitas("Diharapkan nama bidang pada literal struct")?;
                        self.harapkan(
                            JenisToken::TitikDua,
                            "Diharapkan ':' setelah nama bidang literal struct",
                        )?;
                        let nilai = self.urai_ekspresi()?;
                        bidang.push((nama_bidang, nilai));
                        if self.intip().jenis == JenisToken::Koma {
                            self.maju();
                        }
                        self.lewati_baris_baru();
                    }
                    self.harapkan(
                        JenisToken::KurawalTutup,
                        "Diharapkan '}' penutup literal struct",
                    )?;
                    return Ok(Ekspresi::Struktur { nama, bidang });
                }

                if self.intip().jenis == JenisToken::KurungBuka {
                    self.maju();
                    self.lewati_baris_baru();
                    let mut argumen = Vec::new();
                    if self.intip().jenis != JenisToken::KurungTutup {
                        loop {
                            argumen.push(self.urai_ekspresi()?);
                            self.lewati_baris_baru();
                            if self.intip().jenis == JenisToken::Koma {
                                self.maju();
                                self.lewati_baris_baru();
                                if self.intip().jenis == JenisToken::KurungTutup {
                                    break;
                                }
                            } else {
                                break;
                            }
                        }
                    }
                    self.lewati_baris_baru();
                    self.harapkan(
                        JenisToken::KurungTutup,
                        "Diharapkan ')' penutup argumen fungsi",
                    )?;
                    Ok(Ekspresi::PanggilFungsi { nama, argumen })
                } else {
                    Ok(Ekspresi::Identitas(nama))
                }
            }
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

    fn urai_daftar(&mut self) -> Result<Ekspresi, Galat> {
        let mut isi = Vec::new();
        self.lewati_baris_baru();

        if self.intip().jenis != JenisToken::KurungSikuTutup {
            loop {
                isi.push(self.urai_ekspresi()?);
                self.lewati_baris_baru();
                if self.intip().jenis == JenisToken::Koma {
                    self.maju();
                    self.lewati_baris_baru();
                    if self.intip().jenis == JenisToken::KurungSikuTutup {
                        break;
                    }
                } else {
                    break;
                }
            }
        }

        self.lewati_baris_baru();
        self.harapkan(JenisToken::KurungSikuTutup, "Diharapkan ']' penutup daftar")?;
        Ok(Ekspresi::Daftar(isi))
    }

    fn urai_kamus(&mut self) -> Result<Ekspresi, Galat> {
        let mut isi = Vec::new();
        self.lewati_baris_baru();

        if self.intip().jenis != JenisToken::KurawalTutup {
            loop {
                self.lewati_baris_baru();
                let tok = self.maju();
                let kunci = match tok.jenis {
                    JenisToken::Teks(s) => s,
                    JenisToken::Identitas(s) => s,
                    JenisToken::Angka(n) => n.to_string(),
                    _ => {
                        return Err(Galat::sintaks(
                            "Kunci kamus harus teks, angka, atau nama",
                            tok.baris,
                            tok.kolom,
                        ));
                    }
                };

                self.harapkan(JenisToken::TitikDua, "Diharapkan ':' setelah kunci kamus")?;
                self.lewati_baris_baru();
                let nilai = self.urai_ekspresi()?;
                isi.push((kunci, nilai));
                self.lewati_baris_baru();

                if self.intip().jenis == JenisToken::Koma {
                    self.maju();
                    self.lewati_baris_baru();
                    if self.intip().jenis == JenisToken::KurawalTutup {
                        break;
                    }
                } else {
                    break;
                }
            }
        }

        self.lewati_baris_baru();
        self.harapkan(JenisToken::KurawalTutup, "Diharapkan '}' penutup kamus")?;
        Ok(Ekspresi::Kamus(isi))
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
