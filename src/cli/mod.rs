//! Antarmuka baris perintah Svara: dispatch, bantuan, dan mode masukan.

mod berkas;
mod init;
mod install;
mod natif;
mod repl;
mod uji;

use std::io::{self, IsTerminal, Read};
use std::path::Path;

const VERSI: &str = env!("CARGO_PKG_VERSION");

pub fn jalankan() {
    let args: Vec<String> = std::env::args().skip(1).collect();

    if args.is_empty() {
        if io::stdin().is_terminal() {
            repl::repl();
        } else {
            let mut sumber = String::new();
            if let Err(e) = io::stdin().read_to_string(&mut sumber) {
                eprintln!("Galat: gagal membaca stdin: {}", e);
                std::process::exit(1);
            }
            berkas::jalankan_berkas(&sumber, None);
        }
        return;
    }

    match args[0].as_str() {
        "-h" | "--help" => cetak_bantuan(),
        "-V" | "--version" => println!("Svara {}", VERSI),
        "repl" => repl::repl(),
        "uji" | "test" => uji::perintah_uji(&args[1..]),
        "native" | "natif" => natif::perintah_native(&args[1..]),
        "init" | "inisialisasi" => init::perintah_init(&args[1..]),
        "install" | "pasang" => install::perintah_install(&args[1..]),
        "eval" | "-e" => {
            if args.len() < 2 {
                eprintln!("Galat: '{}' membutuhkan kode Svara", args[0]);
                std::process::exit(2);
            }
            let kode = args[1..].join(" ");
            berkas::jalankan_berkas(&kode, None);
        }
        "run" | "jalankan" => {
            let Some(nama) = args.get(1) else {
                eprintln!("Galat: 'svara run' membutuhkan berkas .svr");
                std::process::exit(2);
            };
            jalankan_berkas_cli(nama, &args[2..]);
        }
        "check" | "periksa" => {
            let Some(jalur) = args.get(1) else {
                eprintln!("Galat: 'svara check' membutuhkan berkas .svr");
                std::process::exit(2);
            };
            berkas::periksa_berkas(jalur);
        }
        "--token" | "--ast" => {
            if args.len() < 2 {
                eprintln!("Galat: '{}' membutuhkan nama berkas .svr", args[0]);
                std::process::exit(2);
            }
            let sumber = berkas::baca_berkas(&args[1]);
            if args[0] == "--token" {
                berkas::tampilkan_token(&sumber);
            } else {
                berkas::tampilkan_ast(&sumber);
            }
        }
        opsi if opsi.starts_with('-') => {
            eprintln!("Galat: opsi tidak dikenal '{}'", opsi);
            eprintln!("Jalankan 'svara --help' untuk melihat penggunaan.");
            std::process::exit(2);
        }
        nama => jalankan_berkas_cli(nama, &args[1..]),
    }
}

/// Jalankan berkas dengan argumen program, mendukung pemisah `--` opsional.
fn jalankan_berkas_cli(nama: &str, argumen: &[String]) {
    let sumber = berkas::baca_berkas(nama);
    let dasar = Path::new(nama)
        .parent()
        .map(Path::to_path_buf)
        .filter(|jalur| !jalur.as_os_str().is_empty());
    let argumen = if argumen.first().map(String::as_str) == Some("--") {
        &argumen[1..]
    } else {
        argumen
    };
    berkas::jalankan_berkas_dengan(&sumber, dasar, argumen);
}

fn cetak_bantuan() {
    println!(
        "Svara {} — bahasa pemrograman dinamis berbahasa Indonesia\n\
         \n\
         Penggunaan:\n\
         \x20 svara <berkas.svr>        Jalankan berkas program\n\
         \x20 svara run <berkas.svr>    Jalankan berkas dengan argumen\n\
         \x20 svara eval \"<kode>\"      Jalankan kode langsung\n\
         \x20 svara check <berkas.svr>  Periksa sintaks tanpa menjalankan\n\
         \x20 svara native <berkas.svr> Kompilasi ke biner natif (M1)\n\
         \x20 svara repl                Mulai REPL interaktif\n\
         \x20 svara uji [berkas]        Jalankan blok uji (default: uji.svr)\n\
         \x20 svara init [folder]       Buat kerangka proyek Svara\n\
         \x20 svara install [--dir d]   Pasang biner Svara ke folder\n\
         \x20 svara --token <berkas>    Tampilkan token hasil lexer\n\
         \x20 svara --ast <berkas>      Tampilkan AST hasil parser\n\
         \x20 svara --help              Tampilkan bantuan ini\n\
         \x20 svara --version           Tampilkan versi\n\
         \n\
         Tanpa argumen dan stdin bukan terminal, Svara membaca program dari stdin.\n\
         Contoh: echo 'cetak(\"halo\")' | svara",
        VERSI
    );
}
