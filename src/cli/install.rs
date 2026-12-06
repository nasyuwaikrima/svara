//! Perintah `svara install`: menyalin biner saat ini ke folder tujuan.

use super::VERSI;
use std::fs;
use std::path::{Path, PathBuf};

pub(super) fn perintah_install(args: &[String]) {
    let mut folder: Option<PathBuf> = None;
    let mut prefix: Option<PathBuf> = None;
    let mut i = 0;

    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => {
                println!("Penggunaan: svara install [opsi]");
                println!("  --dir <folder>      pasang langsung ke folder ini");
                println!("  --prefix <folder>   pasang ke <folder>/bin");
                println!("Default: $HOME/.local/bin");
                return;
            }
            "--dir" | "--bin-dir" | "-d" => {
                i += 1;
                let Some(nilai) = args.get(i) else {
                    eprintln!("Galat: '{}' membutuhkan nama folder", args[i - 1]);
                    std::process::exit(2);
                };
                folder = Some(PathBuf::from(nilai));
            }
            "--prefix" => {
                i += 1;
                let Some(nilai) = args.get(i) else {
                    eprintln!("Galat: '--prefix' membutuhkan nama folder");
                    std::process::exit(2);
                };
                prefix = Some(PathBuf::from(nilai));
            }
            lain => {
                eprintln!("Galat: argumen install tidak dikenal '{}'", lain);
                eprintln!("Jalankan 'svara install --help'.");
                std::process::exit(2);
            }
        }
        i += 1;
    }

    if folder.is_some() && prefix.is_some() {
        eprintln!("Galat: pakai salah satu, '--dir' atau '--prefix'");
        std::process::exit(2);
    }

    let folder = folder
        .or_else(|| prefix.map(|jalur| jalur.join("bin")))
        .or_else(|| {
            std::env::var_os("HOME")
                .map(PathBuf::from)
                .map(|home| home.join(".local").join("bin"))
        })
        .unwrap_or_else(|| PathBuf::from(".local/bin"));

    match pasang_biner(&folder) {
        Ok(tujuan) => {
            println!("Svara {} terpasang di {}", VERSI, tujuan.display());
            if ada_di_path(&folder) {
                println!("Folder {} sudah ada di PATH.", folder.display());
            } else {
                println!("Tambahkan folder ini ke PATH:");
                println!("  export PATH=\"{}:$PATH\"", folder.display());
                println!("Atau jalankan ./install.sh dari repo untuk mengatur PATH otomatis.");
            }
        }
        Err(pesan) => {
            eprintln!("Galat: gagal memasang Svara: {}", pesan);
            std::process::exit(1);
        }
    }
}

fn ada_di_path(folder: &Path) -> bool {
    let Ok(target) = fs::canonicalize(folder) else {
        return false;
    };

    std::env::var_os("PATH")
        .map(|jalur| {
            std::env::split_paths(&jalur)
                .any(|kandidat| fs::canonicalize(kandidat).is_ok_and(|jalur| jalur == target))
        })
        .unwrap_or(false)
}

fn pasang_biner(folder: &Path) -> Result<PathBuf, String> {
    let sumber = std::env::current_exe()
        .map_err(|e| format!("tidak bisa menemukan biner saat ini: {}", e))?;
    fs::create_dir_all(folder)
        .map_err(|e| format!("tidak bisa membuat folder '{}': {}", folder.display(), e))?;

    let nama = if cfg!(windows) { "svara.exe" } else { "svara" };
    let tujuan = folder.join(nama);

    if let (Ok(asli), Ok(lama)) = (fs::canonicalize(&sumber), fs::canonicalize(&tujuan))
        && asli == lama
    {
        return Ok(tujuan);
    }

    let sementara = folder.join(format!(".svara-{}.tmp", std::process::id()));
    fs::copy(&sumber, &sementara).map_err(|e| format!("tidak bisa menyalin biner: {}", e))?;

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&sementara, fs::Permissions::from_mode(0o755))
            .map_err(|e| format!("tidak bisa mengatur izin biner: {}", e))?;
    }

    if tujuan.exists() {
        fs::remove_file(&tujuan).map_err(|e| format!("tidak bisa mengganti biner lama: {}", e))?;
    }

    if let Err(e) = fs::rename(&sementara, &tujuan) {
        let _ = fs::remove_file(&sementara);
        return Err(format!("tidak bisa menyelesaikan pemasangan: {}", e));
    }

    Ok(tujuan)
}
