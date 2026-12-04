//! Lapisan bahasa: token, lexer, AST, dan parser.
//!
//! Modul-modul di sini tidak mengetahui apa pun tentang runtime. Pemisahan ini
//! membuat front-end bahasa bisa dipakai ulang untuk alat seperti formatter,
//! linter, atau LSP tanpa menyeret evaluator.

pub mod ast;
pub mod lexer;
pub mod parser;
pub mod token;
