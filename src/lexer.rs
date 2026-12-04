use crate::token::{JenisToken, Token};

pub struct Lexer {
    karakter: Vec<char>,
    posisi: usize,
    baris: usize,
}

impl Lexer {
    pub fn baru(sumber: &str) -> Self {
        Self {
            karakter: sumber.chars().collect(),
            posisi: 0,
            baris: 1,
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
        }
        self.posisi += 1;
        ch
    }

    pub fn tokenisasi(&mut self) -> Result<Vec<Token>, String> {
        let mut daftar_token = Vec::new();

        while let Some(ch) = self.intip() {
            match ch {
                // Lewati spasi & tab
                ' ' | '\t' | '\r' => {
                    self.maju();
                }
                '\n' => {
                    daftar_token.push(Token {
                        jenis: JenisToken::AkhirBaris,
                        baris: self.baris,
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
                    daftar_token.push(Token { jenis: JenisToken::Tambah, baris: self.baris });
                    self.maju();
                }
                '-' => {
                    daftar_token.push(Token { jenis: JenisToken::Kurang, baris: self.baris });
                    self.maju();
                }
                '*' => {
                    daftar_token.push(Token { jenis: JenisToken::Kali, baris: self.baris });
                    self.maju();
                }
                '/' => {
                    daftar_token.push(Token { jenis: JenisToken::Bagi, baris: self.baris });
                    self.maju();
                }
                '(' => {
                    daftar_token.push(Token { jenis: JenisToken::KurungBuka, baris: self.baris });
                    self.maju();
                }
                ')' => {
                    daftar_token.push(Token { jenis: JenisToken::KurungTutup, baris: self.baris });
                    self.maju();
                }
                '{' => {
                    daftar_token.push(Token { jenis: JenisToken::KurawalBuka, baris: self.baris });
                    self.maju();
                }
                '}' => {
                    daftar_token.push(Token { jenis: JenisToken::KurawalTutup, baris: self.baris });
                    self.maju();
                }
                ',' => {
                    daftar_token.push(Token { jenis: JenisToken::Koma, baris: self.baris });
                    self.maju();
                }
                ':' => {
                    daftar_token.push(Token { jenis: JenisToken::TitikDua, baris: self.baris });
                    self.maju();
                }
                '>' => {
                    daftar_token.push(Token { jenis: JenisToken::LebihBesar, baris: self.baris });
                    self.maju();
                }
                '<' => {
                    daftar_token.push(Token { jenis: JenisToken::LebihKecil, baris: self.baris });
                    self.maju();
                }
                '=' => {
                    self.maju();
                    if self.intip() == Some('=') {
                        self.maju();
                        daftar_token.push(Token { jenis: JenisToken::SamaSama, baris: self.baris });
                    } else {
                        daftar_token.push(Token { jenis: JenisToken::SamaDengan, baris: self.baris });
                    }
                }
                '!' if self.intip_berikutnya() == Some('=') => {
                    self.maju();
                    self.maju();
                    daftar_token.push(Token { jenis: JenisToken::TidakSama, baris: self.baris });
                }
                // Teks / String ("...")
                '"' => {
                    let baris_mulai = self.baris;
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
                        return Err(format!("Galat Leksikal di baris {}: Teks tidak ditutup tanda kutip '\"'", baris_mulai));
                    }

                    daftar_token.push(Token {
                        jenis: JenisToken::Teks(isi_teks),
                        baris: baris_mulai,
                    });
                }
                // Angka (Bulat maupun Desimal)
                c if c.is_ascii_digit() => {
                    let baris_mulai = self.baris;
                    let mut angka_str = String::new();

                    while let Some(c) = self.intip() {
                        if c.is_ascii_digit() || c == '.' {
                            angka_str.push(c);
                            self.maju();
                        } else {
                            break;
                        }
                    }

                    let nilai: f64 = angka_str
                        .parse()
                        .map_err(|_| format!("Galat di baris {}: Format angka tidak valid '{}'", baris_mulai, angka_str))?;

                    daftar_token.push(Token {
                        jenis: JenisToken::Angka(nilai),
                        baris: baris_mulai,
                    });
                }
                // Kata Kunci & Nama Variabel (Identitas)
                c if c.is_alphabetic() || c == '_' => {
                    let baris_mulai = self.baris;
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
                        baris: baris_mulai,
                    });
                }
                _ => {
                    return Err(format!("Galat Leksikal di baris {}: Karakter tidak dikenal '{}'", self.baris, ch));
                }
            }
        }

        daftar_token.push(Token {
            jenis: JenisToken::AkhirFile,
            baris: self.baris,
        });

        Ok(daftar_token)
    }
}
