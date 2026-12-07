//! Svara — bahasa pemrograman berbahasa Indonesia dengan interpreter dinamis
//! dan backend natif M1.
//!
//! Crate ini menyediakan tiga wajah:
//!
//! - **API publik** yang kecil untuk menanam Svara di aplikasi Rust lain.
//! - **Interpreter berlapis** (`bahasa` → `runtime`) untuk skrip dinamis.
//! - **Backend natif** (`natif`) untuk mengompilasi subset integer menjadi
//!   ELF64 statis x86-64.
//!
//! Contoh:
//!
//! ```no_run
//! let hasil = svara::jalankan_sumber("cetak(\"halo\")", None);
//! assert!(hasil.is_ok());
//! ```

pub mod bahasa;
pub mod cli;
pub mod diagnostik;
pub mod mesin;
pub mod natif;
pub mod runtime;

use diagnostik::Galat;
use mesin::Mesin;
use std::path::PathBuf;

/// Urai sumber menjadi daftar pernyataan tanpa mengeksekusinya.
pub fn urai_sumber(sumber: &str) -> Result<Vec<bahasa::ast::Pernyataan>, Galat> {
    Mesin::baru().urai(sumber)
}

/// Jalankan sumber Svara dengan evaluator baru.
///
/// `jalur_dasar` menentukan folder untuk menyelesaikan `impor` relatif. Bila
/// `None`, folder kerja saat ini yang dipakai.
pub fn jalankan_sumber(sumber: &str, jalur_dasar: Option<PathBuf>) -> Result<(), Galat> {
    let mut mesin = match jalur_dasar {
        Some(jalur) => Mesin::dengan_jalur_dasar(jalur),
        None => Mesin::baru(),
    };
    mesin.jalankan(sumber)
}
