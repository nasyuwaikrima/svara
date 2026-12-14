//! Perintah `svara native`: kompilasi program ke biner ELF64 statis.

use crate::natif::{OpsiNatif, kompilasi_sumber};
use std::path::{Path, PathBuf};

pub(super) fn perintah_native(args: &[String]) {
    let mut masukan: Option<String> = None;
    let mut keluaran: Option<PathBuf> = None;
    let mut simpan_asm: Option<PathBuf> = None;
    let mut indeks = 0;

    while indeks < args.len() {
        match args[indeks].as_str() {
            "-h" | "--help" => {
                cetak_bantuan();
                return;
            }
            "-o" | "--output" | "--keluaran" => {
                indeks += 1;
                let Some(nilai) = args.get(indeks) else {
                    eprintln!(
                        "Galat: opsi '{}' membutuhkan jalur keluaran",
                        args[indeks - 1]
                    );
                    std::process::exit(2);
                };
                keluaran = Some(PathBuf::from(nilai));
            }
            "--simpan-asm" => {
                indeks += 1;
                let Some(nilai) = args.get(indeks) else {
                    eprintln!("Galat: '--simpan-asm' membutuhkan jalur berkas");
                    std::process::exit(2);
                };
                simpan_asm = Some(PathBuf::from(nilai));
            }
            opsi if opsi.starts_with('-') => {
                eprintln!("Galat: opsi native tidak dikenal '{}'", opsi);
                eprintln!("Jalankan 'svara native --help'.");
                std::process::exit(2);
            }
            lain => {
                if masukan.is_some() {
                    eprintln!("Galat: 'svara native' hanya menerima satu berkas masukan");
                    std::process::exit(2);
                }
                masukan = Some(lain.to_string());
            }
        }
        indeks += 1;
    }

    let Some(masukan) = masukan else {
        eprintln!("Galat: 'svara native' membutuhkan berkas .svr");
        eprintln!("Jalankan 'svara native --help'.");
        std::process::exit(2);
    };

    let sumber = match std::fs::read_to_string(&masukan) {
        Ok(sumber) => sumber,
        Err(e) => {
            eprintln!("Galat: gagal membaca berkas '{}': {}", masukan, e);
            std::process::exit(1);
        }
    };

    let keluaran = keluaran.unwrap_or_else(|| jalur_keluaran_bawaan(&masukan));
    let opsi = OpsiNatif { simpan_asm };

    match kompilasi_sumber(&sumber, &keluaran, &opsi) {
        Ok(hasil) => {
            println!("Biner natif: {}", hasil.keluaran.display());
            if let Some(jalur) = &opsi.simpan_asm {
                println!("Assembly  : {}", jalur.display());
            }
        }
        Err(galat) => {
            galat.cetak(&sumber);
            std::process::exit(1);
        }
    }
}

fn jalur_keluaran_bawaan(masukan: &str) -> PathBuf {
    let jalur = Path::new(masukan);
    let tanpa_ekstensi = jalur.with_extension("");
    if tanpa_ekstensi == jalur {
        PathBuf::from(format!("{}.bin", masukan))
    } else {
        tanpa_ekstensi
    }
}

fn cetak_bantuan() {
    println!(
        "Penggunaan: svara native <berkas.svr> [opsi]\n\
         \n\
         Kompilasi Svara Core menjadi biner ELF64 statis x86-64.\n\
         Perakit dan penulis ELF ada di dalam Svara; GNU as/ld tidak dipakai.\n\
         Biner hasil tidak memerlukan interpreter, libc, atau runtime Svara.\n\
         \n\
         Opsi:\n\
         \x20 -o, --output <jalur>   Jalur biner hasil (default: tanpa ekstensi)\n\
         \x20 --simpan-asm <jalur>   Simpan assembly x86-64 perantara\n\
         \x20 -h, --help             Tampilkan bantuan ini\n\
         \n\
         Didukung F2: variabel, tetap, i64/u8/logika/teks, aritmetika dan\n\
         bitwise/geser, perbandingan, jika/selainnya, selama, untuk, rentang,\n\
         pilih, fungsi dan rekursi, cetak, panjang, ke_teks, daftar homogen,\n\
         potong, gabung, iterasi teks/daftar, pencarian teks, variabel global,\n\
         anotasi tipe, pointer/alamat/dereference, struct, array tetap, alok,\n\
         syscall, baca/tulis/buka/tutup/mmap, serta impor svara:berkas.\n\
         Kamus, closure, serta coba/tangkap belum didukung.\n\
         \n\
         Contoh:\n\
         \x20 svara native halo.svr -o halo\n\
         \x20 ./halo"
    );
}
