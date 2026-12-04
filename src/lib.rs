//! Svara — bahasa pemrograman dinamis berbahasa Indonesia.
//!
//! Crate ini menyediakan dua wajah:
//!
//! - **API publik** yang kecil untuk menanam Svara di aplikasi Rust lain.
//! - **Implementasi berlapis** (`bahasa` → `runtime`) untuk alat dan eksperimen.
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
pub mod runtime;

use bahasa::{lexer::Lexer, parser::Parser};
use diagnostik::Galat;
use runtime::evaluator::Evaluator;
use std::path::PathBuf;

/// Urai sumber menjadi daftar pernyataan tanpa mengeksekusinya.
pub fn urai_sumber(sumber: &str) -> Result<Vec<bahasa::ast::Pernyataan>, Galat> {
    let token = Lexer::baru(sumber).tokenisasi()?;
    Parser::baru(token).urai_program()
}

/// Jalankan sumber Svara dengan evaluator baru.
///
/// `jalur_dasar` menentukan folder untuk menyelesaikan `impor` relatif. Bila
/// `None`, folder kerja saat ini yang dipakai.
pub fn jalankan_sumber(sumber: &str, jalur_dasar: Option<PathBuf>) -> Result<(), Galat> {
    let program = urai_sumber(sumber)?;
    let mut evaluator = Evaluator::baru();
    if let Some(jalur) = jalur_dasar {
        evaluator.atur_jalur_dasar(jalur);
    }
    evaluator.jalankan(&program)
}
