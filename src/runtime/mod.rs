//! Lapisan runtime: representasi nilai, lingkungan scope, evaluator, dan
//! pustaka bawaan.
//!
//! Runtime sengaja tidak bergantung pada CLI. Semua interaksi dengan dunia luar
//! masuk lewat modul bawaan atau evaluator, sehingga bahasa bisa ditanam di
//! aplikasi lain.

pub mod bawaan;
pub mod evaluator;
pub mod fungsi;
mod lingkungan;
pub mod nilai;
