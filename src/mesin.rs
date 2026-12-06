//! Fasad tingkat tinggi untuk menanam Svara.
//!
//! `Mesin` menyembunyikan detail lexer, parser, dan evaluator di balik API
//! yang kecil. Pemakai library cukup membuat satu mesin, lalu memanggil
//! `jalankan` berulang kali bila ingin menjaga state antar potongan kode.

use crate::bahasa::ast::Pernyataan;
use crate::bahasa::lexer::Lexer;
use crate::bahasa::parser::Parser;
use crate::bahasa::token::Token;
use crate::diagnostik::Galat;
use crate::runtime::evaluator::{Evaluator, HasilUji};
use std::path::PathBuf;

pub struct Mesin {
    evaluator: Evaluator,
}

impl Default for Mesin {
    fn default() -> Self {
        Self::baru()
    }
}

impl Mesin {
    pub fn baru() -> Self {
        Self {
            evaluator: Evaluator::baru(),
        }
    }

    /// Buat mesin dengan folder dasar untuk `impor` relatif.
    pub fn dengan_jalur_dasar(jalur: impl Into<PathBuf>) -> Self {
        let mut evaluator = Evaluator::baru();
        evaluator.atur_jalur_dasar(jalur.into());
        Self { evaluator }
    }

    /// Tentukan argumen baris perintah yang bisa dibaca lewat `argumen()`.
    pub fn atur_argumen(&mut self, argumen: Vec<String>) {
        self.evaluator.atur_argumen(argumen);
    }

    pub fn tokenisasi(&self, sumber: &str) -> Result<Vec<Token>, Galat> {
        Lexer::baru(sumber).tokenisasi()
    }

    pub fn urai(&self, sumber: &str) -> Result<Vec<Pernyataan>, Galat> {
        let token = self.tokenisasi(sumber)?;
        Parser::baru(token).urai_program()
    }

    /// Urai lalu jalankan sumber dalam state mesin saat ini.
    pub fn jalankan(&mut self, sumber: &str) -> Result<(), Galat> {
        let program = self.urai(sumber)?;
        self.evaluator.jalankan(&program)
    }

    /// Jalankan program yang sudah diurai. Berguna untuk caching AST.
    pub fn jalankan_program(&mut self, program: &[Pernyataan]) -> Result<(), Galat> {
        self.evaluator.jalankan(program)
    }

    /// Mode REPL: ekspresi level atas dicetak, state tetap hidup.
    pub fn jalankan_interaktif(&mut self, sumber: &str) -> Result<(), Galat> {
        let program = self.urai(sumber)?;
        self.evaluator.jalankan_interaktif(&program)
    }

    /// Jalankan blok `uji` di dalam sumber dan kembalikan hasil tiap uji.
    pub fn jalankan_uji(&mut self, sumber: &str) -> Result<Vec<HasilUji>, Galat> {
        let program = self.urai(sumber)?;
        self.evaluator.jalankan_uji(&program)
    }
}
