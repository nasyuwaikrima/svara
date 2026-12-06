//! Pustaka bawaan Svara.
//!
//! Setiap kelompok fungsi tinggal di modulnya sendiri. `panggil_bawaan`
//! hanya menjalankan registri penangan; detail implementasi tidak perlu
//! diketahui oleh evaluator.

mod berkas;
mod http;
mod inti;
mod io;
mod json;
mod kode;
mod koleksi;
mod matematika;
mod sistem;
mod teks;
mod util;

use crate::runtime::nilai::Nilai;

pub use berkas::jalankan_modul_berkas;
pub use http::{ResponsHttp, jalankan_server_http};
pub use io::tulis_stdout;

type Penangan = fn(&str, &[Nilai]) -> Result<Option<Nilai>, String>;

/// Urutan registri menentukan prioritas pencarian nama bawaan.
const REGISTRI: &[Penangan] = &[
    inti::panggil,
    koleksi::panggil,
    teks::panggil,
    matematika::panggil,
    json::panggil,
    kode::panggil,
    sistem::panggil,
];

/// Panggil fungsi bawaan. `Ok(None)` berarti nama tidak dikenal dan
/// evaluator boleh melanjutkan ke modul atau fungsi pengguna.
pub fn panggil_bawaan(nama: &str, args: &[Nilai]) -> Result<Option<Nilai>, String> {
    for penangan in REGISTRI {
        if let Some(hasil) = penangan(nama, args)? {
            return Ok(Some(hasil));
        }
    }

    Ok(None)
}
