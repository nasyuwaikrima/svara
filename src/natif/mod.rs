//! Backend natif x86-64 untuk Svara Core (F2).
//!
//! Modul ini menerjemahkan AST Core menjadi assembly x86-64, merakitnya, lalu
//! menulis ELF64 statis langsung tanpa GNU binutils. Biner hasil tidak
//! menautkan libc, runtime Svara, atau interpreter.
//!
//! Backend F2 bersifat statis dan deterministik:
//!
//! - nilai `i64`, `u8`, `bool`, dan `teks`; agregat memakai pointer ke arena;
//! - anotasi tipe eksplisit (`: i64`, `*T`, `[N]T`) serta struct dengan tata
//!   letak tetap, literal, akses/ubah bidang, dan auto-deref;
//! - pointer `&`/`*`, penugasan dereference, dan aritmetika pointer;
//! - tanda tangan fungsi (parameter dan tipe kembali) dapat disimpulkan dari
//!   argumen dan `kembali`, atau ditulis eksplisit;
//! - `cetak` untuk bilangan, logika, teks, daftar bilangan, dan daftar teks;
//! - daftar homogen `[...]` dan array tetap `[N]T` di arena, dengan indeks,
//!   `panjang`, `potong`, dan iterasi `untuk ... dalam`;
//! - teks mendukung indeks karakter, `potong`, `kode_karakter`, `karakter`,
//!   `gabung(daftar_teks, pemisah)`, `berisi`, `mulai_dengan`,
//!   `berakhir_dengan`, dan `cari`;
//! - variabel global level atas dapat dibaca dan diubah dari fungsi;
//! - arena umum `alok(ukuran)`, `syscall`, dan `baca`/`tulis`/`buka`/`tutup`/
//!   `mmap`; `impor "svara:berkas"` memakai syscall Linux langsung;
//! - kontrol alur dan operator aritmetika, perbandingan, logika, bitwise,
//!   geser, serta `**` bilangan bulat.
//!
//! Fitur dinamis lain seperti kamus, closure, dan `coba`/`tangkap` ditolak
//! dengan pesan kompilasi yang jelas sampai backend tahap berikutnya siap.

mod codegen;
mod inferensi;
mod perakit;
mod tipe;

use crate::bahasa::ast::Pernyataan;
use crate::diagnostik::Galat;
use crate::mesin::Mesin;
use std::fs;
use std::path::{Path, PathBuf};

/// Opsi tambahan saat mengompilasi program ke biner natif.
#[derive(Debug, Clone, Default)]
pub struct OpsiNatif {
    /// Bila diisi, assembly perantara ikut disimpan ke jalur ini.
    pub simpan_asm: Option<PathBuf>,
}

/// Hasil kompilasi natif.
#[derive(Debug, Clone)]
pub struct HasilNatif {
    /// Jalur biner yang dihasilkan.
    pub keluaran: PathBuf,
    /// Assembly x86-64 yang dirakit menjadi biner.
    pub asm: String,
}

/// Urai sumber Svara lalu kompilasi menjadi biner natif.
pub fn kompilasi_sumber(
    sumber: &str,
    keluaran: &Path,
    opsi: &OpsiNatif,
) -> Result<HasilNatif, Galat> {
    let program = Mesin::baru().urai(sumber)?;
    kompilasi_program(&program, keluaran, opsi)
}

/// Kompilasi AST yang sudah diurai menjadi biner natif.
pub fn kompilasi_program(
    program: &[Pernyataan],
    keluaran: &Path,
    opsi: &OpsiNatif,
) -> Result<HasilNatif, Galat> {
    let inferensi = inferensi::inferensi(program)?;
    let asm = codegen::hasilkan(
        program,
        &inferensi.fungsi,
        &inferensi.global,
        &inferensi.struktur,
    )?;

    if let Some(jalur) = &opsi.simpan_asm {
        if let Some(induk) = jalur.parent().filter(|p| !p.as_os_str().is_empty()) {
            fs::create_dir_all(induk).map_err(|e| {
                Galat::kompilasi(format!(
                    "gagal membuat folder assembly '{}': {}",
                    induk.display(),
                    e
                ))
            })?;
        }
        fs::write(jalur, &asm).map_err(|e| {
            Galat::kompilasi(format!(
                "gagal menulis assembly '{}': {}",
                jalur.display(),
                e
            ))
        })?;
    }

    if let Some(induk) = keluaran.parent().filter(|p| !p.as_os_str().is_empty()) {
        fs::create_dir_all(induk).map_err(|e| {
            Galat::kompilasi(format!(
                "gagal membuat folder keluaran '{}': {}",
                induk.display(),
                e
            ))
        })?;
    }

    perakit::rakit(&asm, keluaran)?;
    Ok(HasilNatif {
        keluaran: keluaran.to_path_buf(),
        asm,
    })
}
