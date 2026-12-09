use crate::bahasa::token::{JenisToken, Token};
use crate::diagnostik::Galat;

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

    fn dorong(&self, daftar: &mut Vec<Token>, jenis: JenisToken, baris: usize, kolom: usize) {
        daftar.push(Token {
            jenis,
            baris,
            kolom,
        });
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
                    self.dorong(
                        &mut daftar_token,
                        JenisToken::AkhirBaris,
                        awal_baris,
                        awal_kolom,
                    );
                    self.maju();
                }
                // Komentar satu baris (//) dan shebang/komentar pagar (#)
                '#' => {
                    while let Some(c) = self.intip() {
                        if c == '\n' {
                            break;
                        }
                        self.maju();
                    }
                }
                '/' if self.intip_berikutnya() == Some('/') => {
                    while let Some(c) = self.intip() {
                        if c == '\n' {
                            break;
                        }
                        self.maju();
                    }
                }
                // Komentar blok (/* ... */)
                '/' if self.intip_berikutnya() == Some('*') => {
                    self.maju();
                    self.maju();
                    let mut tertutup = false;
                    while let Some(c) = self.intip() {
                        if c == '*' && self.intip_berikutnya() == Some('/') {
                            self.maju();
                            self.maju();
                            tertutup = true;
                            break;
                        }
                        self.maju();
                    }
                    if !tertutup {
                        return Err(Galat::leksikal(
                            "Komentar blok tidak ditutup '*/'",
                            awal_baris,
                            awal_kolom,
                        ));
                    }
                }
                // Operator & Tanda Baca
                '+' => {
                    self.maju();
                    let jenis = if self.intip() == Some('=') {
                        self.maju();
                        JenisToken::TambahSama
                    } else {
                        JenisToken::Tambah
                    };
                    self.dorong(&mut daftar_token, jenis, awal_baris, awal_kolom);
                }
                '-' => {
                    self.maju();
                    let jenis = if self.intip() == Some('>') {
                        self.maju();
                        JenisToken::Panah
                    } else if self.intip() == Some('=') {
                        self.maju();
                        JenisToken::KurangSama
                    } else {
                        JenisToken::Kurang
                    };
                    self.dorong(&mut daftar_token, jenis, awal_baris, awal_kolom);
                }
                '*' => {
                    self.maju();
                    let jenis = if self.intip() == Some('*') {
                        self.maju();
                        if self.intip() == Some('=') {
                            self.maju();
                            JenisToken::PangkatSama
                        } else {
                            JenisToken::Pangkat
                        }
                    } else if self.intip() == Some('=') {
                        self.maju();
                        JenisToken::KaliSama
                    } else {
                        JenisToken::Kali
                    };
                    self.dorong(&mut daftar_token, jenis, awal_baris, awal_kolom);
                }
                '/' => {
                    self.maju();
                    let jenis = if self.intip() == Some('=') {
                        self.maju();
                        JenisToken::BagiSama
                    } else {
                        JenisToken::Bagi
                    };
                    self.dorong(&mut daftar_token, jenis, awal_baris, awal_kolom);
                }
                '%' => {
                    self.maju();
                    let jenis = if self.intip() == Some('=') {
                        self.maju();
                        JenisToken::ModuloSama
                    } else {
                        JenisToken::Modulo
                    };
                    self.dorong(&mut daftar_token, jenis, awal_baris, awal_kolom);
                }
                '(' => {
                    self.maju();
                    self.dorong(
                        &mut daftar_token,
                        JenisToken::KurungBuka,
                        awal_baris,
                        awal_kolom,
                    );
                }
                ')' => {
                    self.maju();
                    self.dorong(
                        &mut daftar_token,
                        JenisToken::KurungTutup,
                        awal_baris,
                        awal_kolom,
                    );
                }
                '[' => {
                    self.maju();
                    self.dorong(
                        &mut daftar_token,
                        JenisToken::KurungSikuBuka,
                        awal_baris,
                        awal_kolom,
                    );
                }
                ']' => {
                    self.maju();
                    self.dorong(
                        &mut daftar_token,
                        JenisToken::KurungSikuTutup,
                        awal_baris,
                        awal_kolom,
                    );
                }
                '{' => {
                    self.maju();
                    self.dorong(
                        &mut daftar_token,
                        JenisToken::KurawalBuka,
                        awal_baris,
                        awal_kolom,
                    );
                }
                '}' => {
                    self.maju();
                    self.dorong(
                        &mut daftar_token,
                        JenisToken::KurawalTutup,
                        awal_baris,
                        awal_kolom,
                    );
                }
                ',' => {
                    self.maju();
                    self.dorong(&mut daftar_token, JenisToken::Koma, awal_baris, awal_kolom);
                }
                '.' => {
                    self.maju();
                    self.dorong(&mut daftar_token, JenisToken::Titik, awal_baris, awal_kolom);
                }
                ':' => {
                    self.maju();
                    self.dorong(
                        &mut daftar_token,
                        JenisToken::TitikDua,
                        awal_baris,
                        awal_kolom,
                    );
                }
                '?' => {
                    self.maju();
                    let jenis = if self.intip() == Some('?') {
                        self.maju();
                        JenisToken::GabungKosong
                    } else {
                        JenisToken::Tanya
                    };
                    self.dorong(&mut daftar_token, jenis, awal_baris, awal_kolom);
                }
                ';' => {
                    self.maju();
                    self.dorong(
                        &mut daftar_token,
                        JenisToken::TitikKoma,
                        awal_baris,
                        awal_kolom,
                    );
                }
                '>' => {
                    self.maju();
                    let jenis = if self.intip() == Some('>') {
                        self.maju();
                        JenisToken::GeserKanan
                    } else if self.intip() == Some('=') {
                        self.maju();
                        JenisToken::LebihBesarSama
                    } else {
                        JenisToken::LebihBesar
                    };
                    self.dorong(&mut daftar_token, jenis, awal_baris, awal_kolom);
                }
                '<' => {
                    self.maju();
                    let jenis = if self.intip() == Some('<') {
                        self.maju();
                        JenisToken::GeserKiri
                    } else if self.intip() == Some('=') {
                        self.maju();
                        JenisToken::LebihKecilSama
                    } else {
                        JenisToken::LebihKecil
                    };
                    self.dorong(&mut daftar_token, jenis, awal_baris, awal_kolom);
                }
                '=' => {
                    self.maju();
                    let jenis = if self.intip() == Some('=') {
                        self.maju();
                        JenisToken::SamaSama
                    } else {
                        JenisToken::SamaDengan
                    };
                    self.dorong(&mut daftar_token, jenis, awal_baris, awal_kolom);
                }
                '!' => {
                    self.maju();
                    let jenis = if self.intip() == Some('=') {
                        self.maju();
                        JenisToken::TidakSama
                    } else {
                        JenisToken::Tidak
                    };
                    self.dorong(&mut daftar_token, jenis, awal_baris, awal_kolom);
                }
                '&' if self.intip_berikutnya() == Some('&') => {
                    self.maju();
                    self.maju();
                    self.dorong(&mut daftar_token, JenisToken::Dan, awal_baris, awal_kolom);
                }
                '&' => {
                    self.maju();
                    self.dorong(
                        &mut daftar_token,
                        JenisToken::Ampersand,
                        awal_baris,
                        awal_kolom,
                    );
                }
                '|' if self.intip_berikutnya() == Some('|') => {
                    self.maju();
                    self.maju();
                    self.dorong(&mut daftar_token, JenisToken::Atau, awal_baris, awal_kolom);
                }
                '|' => {
                    self.maju();
                    self.dorong(&mut daftar_token, JenisToken::Pipa, awal_baris, awal_kolom);
                }
                '^' => {
                    self.maju();
                    self.dorong(&mut daftar_token, JenisToken::Karet, awal_baris, awal_kolom);
                }
                '~' => {
                    self.maju();
                    self.dorong(&mut daftar_token, JenisToken::Tilde, awal_baris, awal_kolom);
                }
                // Teks / String ("...")
                '"' => {
                    self.maju(); // lewati kutip pembuka
                    let mut isi_teks = String::new();
                    let mut tertutup = false;

                    while let Some(c) = self.intip() {
                        match c {
                            '"' => {
                                self.maju();
                                tertutup = true;
                                break;
                            }
                            '\\' => {
                                let baris_escape = self.baris;
                                let kolom_escape = self.kolom;
                                self.maju();
                                match self.intip() {
                                    Some('n') => {
                                        isi_teks.push('\n');
                                        self.maju();
                                    }
                                    Some('t') => {
                                        isi_teks.push('\t');
                                        self.maju();
                                    }
                                    Some('r') => {
                                        isi_teks.push('\r');
                                        self.maju();
                                    }
                                    Some('0') => {
                                        isi_teks.push('\0');
                                        self.maju();
                                    }
                                    Some('"') => {
                                        isi_teks.push('"');
                                        self.maju();
                                    }
                                    Some('\\') => {
                                        isi_teks.push('\\');
                                        self.maju();
                                    }
                                    Some(lain) => {
                                        return Err(Galat::leksikal(
                                            format!("Escape '\\{}' tidak dikenal", lain),
                                            baris_escape,
                                            kolom_escape,
                                        ));
                                    }
                                    None => break,
                                }
                            }
                            _ => {
                                isi_teks.push(c);
                                self.maju();
                            }
                        }
                    }

                    if !tertutup {
                        return Err(Galat::leksikal(
                            "Teks tidak ditutup tanda kutip '\"'",
                            awal_baris,
                            awal_kolom,
                        ));
                    }

                    self.dorong(
                        &mut daftar_token,
                        JenisToken::Teks(isi_teks),
                        awal_baris,
                        awal_kolom,
                    );
                }
                // Angka (Bulat maupun Desimal, boleh memakai pemisah '_')
                c if c.is_ascii_digit() => {
                    let mut angka_str = String::new();
                    let mut ada_titik = false;

                    while let Some(c) = self.intip() {
                        if c.is_ascii_digit() {
                            angka_str.push(c);
                            self.maju();
                        } else if c == '_' {
                            self.maju();
                        } else if c == '.'
                            && !ada_titik
                            && self.intip_berikutnya().is_some_and(|n| n.is_ascii_digit())
                        {
                            ada_titik = true;
                            angka_str.push('.');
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

                    self.dorong(
                        &mut daftar_token,
                        JenisToken::Angka(nilai),
                        awal_baris,
                        awal_kolom,
                    );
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
                        "jika" | "bila" => JenisToken::Jika,
                        "selainnya" => JenisToken::Selainnya,
                        "pilih" => JenisToken::Pilih,
                        "kasus" => JenisToken::Kasus,
                        "ulang" | "selama" => JenisToken::Ulang,
                        "untuk" => JenisToken::Untuk,
                        "dalam" => JenisToken::Dalam,
                        "kembali" => JenisToken::Kembali,
                        "hentikan" => JenisToken::Hentikan,
                        "lanjut" => JenisToken::Lanjut,
                        "coba" => JenisToken::Coba,
                        "tangkap" => JenisToken::Tangkap,
                        "akhirnya" => JenisToken::Akhirnya,
                        "lempar" => JenisToken::Lempar,
                        "uji" => JenisToken::Uji,
                        "benar" => JenisToken::Benar,
                        "salah" => JenisToken::Salah,
                        "kosong" => JenisToken::Kosong,
                        "dan" => JenisToken::Dan,
                        "atau" => JenisToken::Atau,
                        "tidak" => JenisToken::Tidak,
                        "struct" | "struktur" => JenisToken::Struktur,
                        _ => JenisToken::Identitas(kata),
                    };

                    self.dorong(&mut daftar_token, jenis, awal_baris, awal_kolom);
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
