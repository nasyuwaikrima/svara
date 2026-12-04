use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum JenisGalat {
    Leksikal,
    Sintaks,
    Runtime,
}

impl fmt::Display for JenisGalat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            JenisGalat::Leksikal => write!(f, "Leksikal"),
            JenisGalat::Sintaks => write!(f, "Sintaks"),
            JenisGalat::Runtime => write!(f, "Runtime"),
        }
    }
}

/// Galat Svara beserta posisi sumbernya (bila diketahui).
#[derive(Debug, Clone)]
pub struct Galat {
    pub jenis: JenisGalat,
    pub pesan: String,
    pub baris: Option<usize>,
    pub kolom: Option<usize>,
}

impl Galat {
    pub fn leksikal(pesan: impl Into<String>, baris: usize, kolom: usize) -> Self {
        Self {
            jenis: JenisGalat::Leksikal,
            pesan: pesan.into(),
            baris: Some(baris),
            kolom: Some(kolom),
        }
    }

    pub fn sintaks(pesan: impl Into<String>, baris: usize, kolom: usize) -> Self {
        Self {
            jenis: JenisGalat::Sintaks,
            pesan: pesan.into(),
            baris: Some(baris),
            kolom: Some(kolom),
        }
    }

    pub fn runtime(pesan: impl Into<String>) -> Self {
        Self {
            jenis: JenisGalat::Runtime,
            pesan: pesan.into(),
            baris: None,
            kolom: None,
        }
    }
}

impl fmt::Display for Galat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match (self.baris, self.kolom) {
            (Some(baris), Some(kolom)) => write!(
                f,
                "Galat {} di baris {}, kolom {}: {}",
                self.jenis, baris, kolom, self.pesan
            ),
            _ => write!(f, "{}", self.pesan),
        }
    }
}

impl From<String> for Galat {
    fn from(pesan: String) -> Self {
        Galat::runtime(pesan)
    }
}
