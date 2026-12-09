//! Tipe statis yang dikenal backend natif M1.
//!
//! Modul ini dipisahkan agar analisis tipe dan code generator memakai definisi
//! yang sama tanpa saling bergantung pada detail implementasi masing-masing.

/// Tipe statis yang dikenal backend M1.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Tipe {
    Bilangan,
    Logika,
    Teks,
    Daftar,
    DaftarTeks,
    Kosong,
}

impl Tipe {
    pub(super) fn nama(self) -> &'static str {
        match self {
            Tipe::Bilangan => "bilangan",
            Tipe::Logika => "logika",
            Tipe::Teks => "teks",
            Tipe::Daftar => "daftar",
            Tipe::DaftarTeks => "daftar teks",
            Tipe::Kosong => "kosong",
        }
    }
}
