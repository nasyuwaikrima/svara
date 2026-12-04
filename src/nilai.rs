use std::fmt;
use std::rc::Rc;

/// Nilai runtime yang bisa dipegang oleh variabel Svara.
///
/// `Teks` memakai `Rc<str>` agar penyalinan nilai (misalnya saat masuk ke
/// scope fungsi) tetap murah tanpa menyalin isi string.
#[derive(Debug, Clone, PartialEq)]
pub enum Nilai {
    Angka(f64),
    Teks(Rc<str>),
    Logika(bool),
    Kosong,
}

impl Nilai {
    pub fn teks(isi: impl AsRef<str>) -> Self {
        Nilai::Teks(Rc::from(isi.as_ref()))
    }

    pub fn tipe(&self) -> &'static str {
        match self {
            Nilai::Angka(_) => "angka",
            Nilai::Teks(_) => "teks",
            Nilai::Logika(_) => "logika",
            Nilai::Kosong => "kosong",
        }
    }
}

impl fmt::Display for Nilai {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Nilai::Angka(n) => {
                if n.fract() == 0.0 && n.is_finite() {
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
