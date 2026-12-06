use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum JenisGalat {
    Leksikal,
    Sintaks,
    Kompilasi,
    Runtime,
}

impl fmt::Display for JenisGalat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            JenisGalat::Leksikal => write!(f, "Leksikal"),
            JenisGalat::Sintaks => write!(f, "Sintaks"),
            JenisGalat::Kompilasi => write!(f, "Kompilasi"),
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
    /// Cetak galat ke stderr beserta cuplikan baris dan penanda kolom.
    pub fn cetak(&self, sumber: &str) {
        eprintln!("{}", self);

        let (Some(baris), Some(kolom)) = (self.baris, self.kolom) else {
            return;
        };

        let Some(teks) = sumber.lines().nth(baris.saturating_sub(1)) else {
            return;
        };

        let nomor = baris.to_string();
        let padding = " ".repeat(nomor.len());
        // Hitung lebar kolom dengan tab dianggap 4 spasi agar caret tetap sejajar.
        let lebar_caret: usize = teks
            .chars()
            .take(kolom.saturating_sub(1))
            .map(|c| if c == '\t' { 4 } else { 1 })
            .sum();

        eprintln!(" {} | {}", nomor, teks.replace('\t', "    "));
        eprintln!(" {} | {}^", padding, " ".repeat(lebar_caret));
    }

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

    pub fn kompilasi(pesan: impl Into<String>) -> Self {
        Self {
            jenis: JenisGalat::Kompilasi,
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
