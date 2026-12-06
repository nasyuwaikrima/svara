//! Penghubung ke GNU assembler dan linker selama milestone M1.
//!
//! Emitter ELF langsung belum ada pada tahap ini. Backend menghasilkan
//! assembly yang mudah diaudit, lalu `as`/`ld` membentuk ELF64 statis.
//! Nama perkakas dapat diganti lewat `SVARA_AS` dan `SVARA_LD`.

use crate::diagnostik::Galat;
use std::ffi::OsStr;
use std::fs;
use std::path::Path;
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

static NOMOR_SEMENTARA: AtomicUsize = AtomicUsize::new(0);

pub(super) fn rakit(asm: &str, keluaran: &Path) -> Result<(), Galat> {
    let nomor = NOMOR_SEMENTARA.fetch_add(1, Ordering::Relaxed);
    let dasar = format!("svara-natif-{}-{}", std::process::id(), nomor);
    let folder = std::env::temp_dir();
    let jalur_asm = folder.join(format!("{}.s", dasar));
    let jalur_obj = folder.join(format!("{}.o", dasar));

    fs::write(&jalur_asm, asm).map_err(|e| {
        Galat::kompilasi(format!(
            "gagal menulis assembly sementara '{}': {}",
            jalur_asm.display(),
            e
        ))
    })?;

    let hasil = (|| {
        jalankan_perkakas(
            "as",
            "SVARA_AS",
            &[
                OsStr::new("--64"),
                OsStr::new("-o"),
                jalur_obj.as_os_str(),
                jalur_asm.as_os_str(),
            ],
        )?;
        jalankan_perkakas(
            "ld",
            "SVARA_LD",
            &[
                OsStr::new("-o"),
                keluaran.as_os_str(),
                jalur_obj.as_os_str(),
            ],
        )
    })();

    let _ = fs::remove_file(&jalur_asm);
    let _ = fs::remove_file(&jalur_obj);
    hasil
}

fn jalankan_perkakas(program: &str, variabel: &str, args: &[&OsStr]) -> Result<(), Galat> {
    let program = std::env::var(variabel).unwrap_or_else(|_| program.to_string());

    let keluaran = Command::new(&program).args(args).output().map_err(|e| {
        if e.kind() == std::io::ErrorKind::NotFound {
            Galat::kompilasi(format!(
                "'{}' tidak ditemukan; backend natif M1 membutuhkan GNU binutils (as, ld)",
                program
            ))
        } else {
            Galat::kompilasi(format!("gagal menjalankan '{}': {}", program, e))
        }
    })?;

    if !keluaran.status.success() {
        let pesan = String::from_utf8_lossy(&keluaran.stderr);
        let pesan = pesan.trim();
        return Err(Galat::kompilasi(format!(
            "'{}' gagal: {}",
            program,
            if pesan.is_empty() {
                "tanpa pesan"
            } else {
                pesan
            }
        )));
    }

    Ok(())
}
