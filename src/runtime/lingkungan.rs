//! Manajemen scope runtime.
//!
//! Evaluator tidak lagi menyentuh `Vec<HashMap<...>>` secara langsung. Semua
//! aturan pencarian, deklarasi, dan mutasi variabel dikurung di tipe
//! `Lingkungan`, sehingga detail representasi scope bisa diganti tanpa
//! mengubah evaluator.
//!
//! Setiap scope dibungkus `Rc<RefCell<...>>`. Salinan `Lingkungan` berbagi
//! scope yang sama; inilah yang membuat closure bisa menangkap variabel luar
//! dan melihat perubahannya, bukan sekadar salinan nilai saat dibuat.

use crate::runtime::nilai::Nilai;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

#[derive(Clone)]
struct EntriMemori {
    nilai: Nilai,
    konstan: bool,
}

type Scope = Rc<RefCell<HashMap<String, EntriMemori>>>;

/// Tumpukan scope leksikal. Scope paling akhir adalah scope aktif.
#[derive(Clone)]
pub(crate) struct Lingkungan {
    tumpukan: Vec<Scope>,
}

impl Lingkungan {
    pub fn baru() -> Self {
        Self {
            tumpukan: vec![Rc::new(RefCell::new(HashMap::new()))],
        }
    }

    pub fn dorong_scope(&mut self) {
        self.tumpukan.push(Rc::new(RefCell::new(HashMap::new())));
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
        if let Some(scope) = self.tumpukan.last() {
            scope
                .borrow_mut()
                .insert(nama.to_string(), EntriMemori { nilai, konstan });
        }
    }

    /// Cari nilai dari scope terdalam ke global, lalu salin nilainya.
    pub fn cari(&self, nama: &str) -> Option<Nilai> {
        self.tumpukan
            .iter()
            .rev()
            .find_map(|scope| scope.borrow().get(nama).map(|entri| entri.nilai.clone()))
    }

    /// Ubah variabel yang sudah ada. Konstanta ditolak, dan nama yang tidak
    /// ditemukan menghasilkan galat memori.
    pub fn ubah(&mut self, nama: &str, nilai: Nilai) -> Result<(), String> {
        for scope in self.tumpukan.iter().rev() {
            let mut isi = scope.borrow_mut();
            if let Some(entri) = isi.get_mut(nama) {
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
