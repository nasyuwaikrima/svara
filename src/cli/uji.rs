//! Perintah `svara uji`: menjalankan blok `uji` pada satu atau banyak berkas.

use super::berkas::baca_berkas;
use crate::mesin::Mesin;
use std::fs;
use std::path::{Path, PathBuf};

pub(super) fn perintah_uji(args: &[String]) {
    let mut target: Vec<PathBuf> = Vec::new();

    for arg in args {
        match arg.as_str() {
            "-h" | "--help" => {
                println!("Penggunaan: svara uji [berkas|folder ...]");
                println!("Tanpa argumen, Svara mencari uji.svr, lalu folder tests/.");
                return;
            }
            opsi if opsi.starts_with('-') => {
                eprintln!("Galat: opsi uji tidak dikenal '{}'", opsi);
                std::process::exit(2);
            }
            lain => target.push(PathBuf::from(lain)),
        }
    }

    let daftar = if target.is_empty() {
        if Path::new("uji.svr").exists() {
            vec![PathBuf::from("uji.svr")]
        } else if Path::new("tests").is_dir() {
            kumpulkan_berkas_svr(Path::new("tests"))
        } else {
            eprintln!("Galat: tidak ada uji.svr di folder ini");
            eprintln!("Pakai: svara uji <berkas.svr|folder>");
            std::process::exit(2);
        }
    } else {
        let mut daftar = Vec::new();
        for jalur in target {
            if jalur.is_dir() {
                daftar.extend(kumpulkan_berkas_svr(&jalur));
            } else {
                daftar.push(jalur);
            }
        }
        daftar
    };

    if daftar.is_empty() {
        eprintln!("Galat: tidak ada berkas .svr yang bisa diuji");
        std::process::exit(2);
    }

    let banyak = daftar.len() > 1;
    let mut total_lulus = 0;
    let mut total_gagal = 0;
    let mut total_berkas_gagal = 0;

    for berkas in &daftar {
        match jalankan_uji_satu(berkas) {
            Ok((lulus, gagal)) => {
                total_lulus += lulus;
                total_gagal += gagal;
                if gagal > 0 {
                    total_berkas_gagal += 1;
                }
            }
            Err(()) => total_berkas_gagal += 1,
        }
    }

    if banyak {
        println!();
        println!(
            "Total: {} lulus, {} gagal dari {} berkas",
            total_lulus,
            total_gagal,
            daftar.len()
        );
    }

    if total_berkas_gagal > 0 || total_gagal > 0 {
        std::process::exit(1);
    }
}

fn jalankan_uji_satu(berkas: &Path) -> Result<(usize, usize), ()> {
    let sumber = baca_berkas(&berkas.to_string_lossy());
    let dasar = berkas
        .parent()
        .map(Path::to_path_buf)
        .filter(|jalur| !jalur.as_os_str().is_empty());

    let hasil = {
        let mut mesin = match dasar {
            Some(jalur) => Mesin::dengan_jalur_dasar(jalur),
            None => Mesin::baru(),
        };
        mesin.jalankan_uji(&sumber)
    };

    let hasil = match hasil {
        Ok(hasil) => hasil,
        Err(galat) => {
            galat.cetak(&sumber);
            return Err(());
        }
    };

    if hasil.is_empty() {
        eprintln!(
            "Galat: tidak ada blok 'uji' di '{}'. Tambahkan misalnya: uji \"nama\" {{ ... }}",
            berkas.display()
        );
        return Ok((0, 1));
    }

    println!("Menguji {}...", berkas.display());
    let mut gagal = 0;
    for uji in &hasil {
        if uji.lulus {
            println!("  lulus  {}", uji.nama);
        } else {
            gagal += 1;
            println!("  gagal  {}", uji.nama);
            if let Some(pesan) = &uji.pesan {
                for baris in pesan.lines() {
                    println!("         {}", baris);
                }
            }
        }
    }

    let lulus = hasil.len() - gagal;
    println!();
    println!("{} lulus, {} gagal", lulus, gagal);
    Ok((lulus, gagal))
}

/// Kumpulkan berkas `.svr` di dalam folder (rekursif), terurut agar hasil uji
/// deterministik.
fn kumpulkan_berkas_svr(folder: &Path) -> Vec<PathBuf> {
    fn jelajahi(folder: &Path, hasil: &mut Vec<PathBuf>) {
        let Ok(entri) = fs::read_dir(folder) else {
            return;
        };
        for entri in entri.flatten() {
            let jalur = entri.path();
            if jalur.is_dir() {
                jelajahi(&jalur, hasil);
            } else if jalur.extension().is_some_and(|ekstensi| ekstensi == "svr") {
                hasil.push(jalur);
            }
        }
    }

    let mut hasil = Vec::new();
    jelajahi(folder, &mut hasil);
    hasil.sort();
    hasil
}
