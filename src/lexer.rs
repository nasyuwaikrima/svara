use crate::galat::Galat;
use crate::token::{JenisToken, Token};

pub struct Lexer {
    karakter: Vec<char>,
    posisi: usize,
    baris: usize,
    kolom: usize,
}

impl Lexer {
    pub fn baru(sumber: &str) -> Self {
        Self {
            karakter: sumber.chars().collect(),
            posisi: 0,
            baris: 1,
            kolom: 1,
        }
    }

    fn intip(&self) -> Option<char> {
        self.karakter.get(self.posisi).copied()
    }

    fn intip_berikutnya(&self) -> Option<char> {
        self.karakter.get(self.posisi + 1).copied()
    }

    fn maju(&mut self) -> Option<char> {
        let ch = self.intip();
        if ch == Some('\n') {
            self.baris += 1;
            self.kolom = 1;
        } else {
            self.kolom += 1;
        }
        self.posisi += 1;
        ch
    }

    pub fn tokenisasi(&mut self) -> Result<Vec<Token>, Galat> {
        let mut daftar_token = Vec::new();

        while let Some(ch) = self.intip() {
            let awal_baris = self.baris;
            let awal_kolom = self.kolom;

            match ch {
                // Lewati spasi & tab
                ' ' | '\t' | '\r' => {
                    self.maju();
                }
                '\n' => {
                    daftar_token.push(Token {
                        jenis: JenisToken::AkhirBaris,
                        baris: awal_baris,
                        kolom: awal_kolom,
                    });
                    self.maju();
                }
                // Komentar satu baris (//)
                '/' if self.intip_berikutnya() == Some('/') => {
                    while let Some(c) = self.intip() {
                        if c == '\n' {
                            break;
                        }
                        self.maju();
                    }
                }
                // Operator & Tanda Baca
                '+' => {
                    daftar_token.push(Token {
                        jenis: JenisToken::Tambah,
                        baris: awal_baris,
                        kolom: awal_kolom,
                    });
                    self.maju();
                }
                '-' => {
                    daftar_token.push(Token {
                        jenis: JenisToken::Kurang,
                        baris: awal_baris,
                        kolom: awal_kolom,
                    });
                    self.maju();
                }
                '*' => {
                    daftar_token.push(Token {
                        jenis: JenisToken::Kali,
                        baris: awal_baris,
                        kolom: awal_kolom,
                    });
                    self.maju();
                }
                '/' => {
                    daftar_token.push(Token {
                        jenis: JenisToken::Bagi,
                        baris: awal_baris,
                        kolom: awal_kolom,
                    });
                    self.maju();
                }
                '(' => {
                    daftar_token.push(Token {
                        jenis: JenisToken::KurungBuka,
                        baris: awal_baris,
                        kolom: awal_kolom,
                    });
                    self.maju();
                }
                ')' => {
                    daftar_token.push(Token {
                        jenis: JenisToken::KurungTutup,
                        baris: awal_baris,
                        kolom: awal_kolom,
                    });
                    self.maju();
                }
                '{' => {
                    daftar_token.push(Token {
                        jenis: JenisToken::KurawalBuka,
                        baris: awal_baris,
                        kolom: awal_kolom,
                    });
                    self.maju();
                }
                '}' => {
                    daftar_token.push(Token {
                        jenis: JenisToken::KurawalTutup,
                        baris: awal_baris,
                        kolom: awal_kolom,
                    });
                    self.maju();
                }
                ',' => {
                    daftar_token.push(Token {
                        jenis: JenisToken::Koma,
                        baris: awal_baris,
                        kolom: awal_kolom,
                    });
                    self.maju();
                }
                ':' => {
                    daftar_token.push(Token {
                        jenis: JenisToken::TitikDua,
                        baris: awal_baris,
                        kolom: awal_kolom,
                    });
                    self.maju();
                }
                '>' => {
                    daftar_token.push(Token {
                        jenis: JenisToken::LebihBesar,
                        baris: awal_baris,
                        kolom: awal_kolom,
                    });
                    self.maju();
                }
                '<' => {
                    daftar_token.push(Token {
                        jenis: JenisToken::LebihKecil,
                        baris: awal_baris,
                        kolom: awal_kolom,
                    });
                    self.maju();
                }
                '=' => {
                    self.maju();
                    if self.intip() == Some('=') {
                        self.maju();
                        daftar_token.push(Token {
                            jenis: JenisToken::SamaSama,
                            baris: awal_baris,
                            kolom: awal_kolom,
                        });
                    } else {
                        daftar_token.push(Token {
                            jenis: JenisToken::SamaDengan,
                            baris: awal_baris,
                            kolom: awal_kolom,
                        });
                    }
                }
                '!' if self.intip_berikutnya() == Some('=') => {
                    self.maju();
                    self.maju();
                    daftar_token.push(Token {
                        jenis: JenisToken::TidakSama,
                        baris: awal_baris,
                        kolom: awal_kolom,
                    });
                }
                // Teks / String ("...")
                '"' => {
                    self.maju(); // lewati kutip pembuka
                    let mut isi_teks = String::new();
                    let mut tertutup = false;

                    while let Some(c) = self.intip() {
                        if c == '"' {
                            self.maju();
                            tertutup = true;
                            break;
                        }
                        isi_teks.push(c);
                        self.maju();
                    }

                    if !tertutup {
                        return Err(Galat::leksikal(
                            "Teks tidak ditutup tanda kutip '\"'",
                            awal_baris,
                            awal_kolom,
                        ));
                    }

                    daftar_token.push(Token {
                        jenis: JenisToken::Teks(isi_teks),
                        baris: awal_baris,
                        kolom: awal_kolom,
                    });
                }
                // Angka (Bulat maupun Desimal)
                c if c.is_ascii_digit() => {
                    let mut angka_str = String::new();

                    while let Some(c) = self.intip() {
                        if c.is_ascii_digit() || c == '.' {
                            angka_str.push(c);
                            self.maju();
                        } else {
                            break;
                        }
                    }

                    let nilai: f64 = angka_str.parse().map_err(|_| {
                        Galat::leksikal(
                            format!("Format angka tidak valid '{}'", angka_str),
                            awal_baris,
                            awal_kolom,
                        )
                    })?;

                    daftar_token.push(Token {
                        jenis: JenisToken::Angka(nilai),
                        baris: awal_baris,
                        kolom: awal_kolom,
                    });
                }
                // Kata Kunci & Nama Variabel (Identitas)
                c if c.is_alphabetic() || c == '_' => {
                    let mut kata = String::new();

                    while let Some(c) = self.intip() {
                        if c.is_alphanumeric() || c == '_' {
                            kata.push(c);
                            self.maju();
                        } else {
                            break;
                        }
                    }

                    let jenis = match kata.as_str() {
                        "impor" => JenisToken::Impor,
                        "tetap" => JenisToken::Tetap,
                        "variabel" => JenisToken::Variabel,
                        "fungsi" => JenisToken::Fungsi,
                        "jika" => JenisToken::Jika,
                        "selainnya" => JenisToken::Selainnya,
                        "ulang" => JenisToken::Ulang,
                        "kembali" => JenisToken::Kembali,
                        "benar" => JenisToken::Benar,
                        "salah" => JenisToken::Salah,
                        _ => JenisToken::Identitas(kata),
                    };

                    daftar_token.push(Token {
                        jenis,
                        baris: awal_baris,
                        kolom: awal_kolom,
                    });
                }
                _ => {
                    return Err(Galat::leksikal(
                        format!("Karakter tidak dikenal '{}'", ch),
                        awal_baris,
                        awal_kolom,
                    ));
                }
            }
        }

        daftar_token.push(Token {
            jenis: JenisToken::AkhirFile,
            baris: self.baris,
            kolom: self.kolom,
        });

        Ok(daftar_token)
    }
}
