//! Nilai fungsi yang bisa disimpan di variabel, dikirim sebagai argumen, dan
//! dikembalikan dari fungsi lain.
//!
//! `Fungsi` menyimpan AST parameter/blok beserta lingkungan leksikal saat
//! fungsi dibuat. Lingkungan tersebut berbagi scope dengan pemilik aslinya,
//! sehingga closure dapat membaca dan mengubah variabel yang ditangkap.

use crate::bahasa::ast::{Parameter, Pernyataan};
use crate::runtime::lingkungan::Lingkungan;
use std::fmt;
use std::rc::Rc;

pub struct Fungsi {
    pub(crate) nama: Option<Rc<str>>,
    pub(crate) parameter: Rc<[Parameter]>,
    pub(crate) blok: Rc<[Pernyataan]>,
    pub(crate) lingkungan: Lingkungan,
}

impl Fungsi {
    pub(crate) fn baru(
        nama: Option<&str>,
        parameter: Vec<Parameter>,
        blok: Vec<Pernyataan>,
        lingkungan: Lingkungan,
    ) -> Self {
        Self {
            nama: nama.map(Rc::from),
            parameter: Rc::from(parameter),
            blok: Rc::from(blok),
            lingkungan,
        }
    }

    pub(crate) fn nama_tampilan(&self) -> &str {
        self.nama.as_deref().unwrap_or("<anonim>")
    }

    pub(crate) fn jumlah_parameter(&self) -> usize {
        self.parameter.len()
    }

    /// Jumlah parameter yang wajib diisi (tanpa nilai bawaan).
    pub(crate) fn jumlah_wajib(&self) -> usize {
        self.parameter
            .iter()
            .filter(|parameter| parameter.bawaan.is_none())
            .count()
    }

    pub(crate) fn parameter(&self) -> &[Parameter] {
        &self.parameter
    }

    pub(crate) fn blok(&self) -> &[Pernyataan] {
        &self.blok
    }

    pub(crate) fn lingkungan(&self) -> &Lingkungan {
        &self.lingkungan
    }
}

impl fmt::Debug for Fungsi {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Fungsi")
            .field("nama", &self.nama)
            .field("parameter", &self.parameter)
            .finish_non_exhaustive()
    }
}
