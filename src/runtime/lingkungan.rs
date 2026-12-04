//! Manajemen scope runtime.
//!
//! Evaluator tidak lagi menyentuh `Vec<HashMap<...>>` secara langsung. Semua
//! aturan pencarian, deklarasi, dan mutasi variabel dikurung di tipe
//! `Lingkungan`, sehingga detail representasi scope bisa diganti tanpa
//! mengubah evaluator.

use crate::runtime::nilai::Nilai;
use std::collections::HashMap;

#[derive(Clone)]
struct EntriMemori {
    nilai: Nilai,
    konstan: bool,
}

/// Tumpukan scope leksikal. Scope paling akhir adalah scope aktif.
pub(crate) struct Lingkungan {
    tumpukan: Vec<HashMap<String, EntriMemori>>,
}

impl Lingkungan {
    pub fn baru() -> Self {
        Self {
            tumpukan: vec![HashMap::new()],
        }
    }

    pub fn dorong_scope(&mut self) {
        self.tumpukan.push(HashMap::new());
    }

    pub fn buang_scope(&mut self) {
        // Scope global tidak pernah dibuang.
        if self.tumpukan.len() > 1 {
            self.tumpukan.pop();
        }
    }

    /// Deklarasikan nama di scope aktif. Nama yang sama di scope yang sama
    /// akan ditimpa, mengikuti semantik redeklarasi Svara.
    pub fn deklarasikan(&mut self, nama: &str, nilai: Nilai, konstan: bool) {
        if let Some(scope) = self.tumpukan.last_mut() {
            scope.insert(nama.to_string(), EntriMemori { nilai, konstan });
        }
    }

    /// Cari nilai dari scope terdalam ke global, lalu salin nilainya.
    pub fn cari(&self, nama: &str) -> Option<Nilai> {
        self.tumpukan
            .iter()
            .rev()
            .find_map(|scope| scope.get(nama).map(|entri| entri.nilai.clone()))
    }

    /// Ubah variabel yang sudah ada. Konstanta ditolak, dan nama yang tidak
    /// ditemukan menghasilkan galat memori.
    pub fn ubah(&mut self, nama: &str, nilai: Nilai) -> Result<(), String> {
        for scope in self.tumpukan.iter_mut().rev() {
            if let Some(entri) = scope.get_mut(nama) {
                if entri.konstan {
                    return Err(format!(
                        "Galat Memori: Tidak dapat mengubah nilai konstanta 'tetap {}'!",
                        nama
                    ));
                }
                entri.nilai = nilai;
                return Ok(());
            }
        }

        Err(format!(
            "Galat Memori: Variabel '{}' belum dideklarasikan!",
            nama
        ))
    }
}
