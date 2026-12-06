//! Pembacaan, eksekusi, dan inspeksi berkas program.

use crate::mesin::Mesin;
use std::fs;
use std::path::PathBuf;

pub(super) fn baca_berkas(jalur: &str) -> String {
    match fs::read_to_string(jalur) {
        Ok(sumber) => sumber,
        Err(e) => {
            eprintln!("Galat: gagal membaca berkas '{}': {}", jalur, e);
            std::process::exit(1);
        }
    }
}

pub(super) fn jalankan_berkas(sumber: &str, jalur_dasar: Option<PathBuf>) {
    jalankan_berkas_dengan(sumber, jalur_dasar, &[]);
}

pub(super) fn jalankan_berkas_dengan(
    sumber: &str,
    jalur_dasar: Option<PathBuf>,
    argumen: &[String],
) {
    let hasil = {
        let mut mesin = match jalur_dasar {
            Some(jalur) => Mesin::dengan_jalur_dasar(jalur),
            None => Mesin::baru(),
        };
        mesin.atur_argumen(argumen.to_vec());
        mesin.jalankan(sumber)
    };

    if let Err(galat) = hasil {
        galat.cetak(sumber);
        std::process::exit(1);
    }
}

pub(super) fn periksa_berkas(jalur: &str) {
    let sumber = baca_berkas(jalur);
    match Mesin::baru().urai(&sumber) {
        Ok(program) => {
            println!("OK: {} ({} pernyataan)", jalur, program.len());
        }
        Err(galat) => {
            galat.cetak(&sumber);
            std::process::exit(1);
        }
    }
}

pub(super) fn tampilkan_token(sumber: &str) {
    match Mesin::baru().tokenisasi(sumber) {
        Ok(tokens) => {
            for token in &tokens {
                println!(
                    "Baris {:02} | Kolom {:02} | {:?}",
                    token.baris, token.kolom, token.jenis
                );
            }
        }
        Err(galat) => {
            galat.cetak(sumber);
            std::process::exit(1);
        }
    }
}

pub(super) fn tampilkan_ast(sumber: &str) {
    match Mesin::baru().urai(sumber) {
        Ok(program) => {
            for pernyataan in &program {
                println!("{:#?}", pernyataan);
            }
        }
        Err(galat) => {
            galat.cetak(sumber);
            std::process::exit(1);
        }
    }
}
