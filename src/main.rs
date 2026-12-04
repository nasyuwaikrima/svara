mod ast;
mod evaluator;
mod galat;
mod lexer;
mod nilai;
mod parser;
mod stdlib;
mod token;

use evaluator::Evaluator;
use galat::Galat;
use lexer::Lexer;
use parser::Parser;
use std::env;
use std::fs;

/// Cetak galat beserta cuplikan baris kode dan penanda kolom.
fn tampilkan_galat(galat: &Galat, sumber: &str) {
    eprintln!("{}", galat);

    let (Some(baris), Some(kolom)) = (galat.baris, galat.kolom) else {
        return;
    };

    let Some(teks) = sumber.lines().nth(baris.saturating_sub(1)) else {
        return;
    };

    let nomor = baris.to_string();
    let padding = " ".repeat(nomor.len());
    // Hitung lebar kolom dengan tab dianggap 4 spasi agar caret tetap sejajar.
    let lebar_caret: usize = teks
        .chars()
        .take(kolom.saturating_sub(1))
        .map(|c| if c == '\t' { 4 } else { 1 })
        .sum();

    eprintln!(" {} | {}", nomor, teks.replace('\t', "    "));
    eprintln!(" {} | {}^", padding, " ".repeat(lebar_caret));
}

fn keluar_dengan_galat(galat: &Galat, sumber: &str) -> ! {
    tampilkan_galat(galat, sumber);
    std::process::exit(1);
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Penggunaan: svara [--token | --ast] <nama_file.svr>");
        std::process::exit(1);
    }

    let (mode, nama_file) = if args[1].starts_with("--") {
        if args.len() < 3 {
            eprintln!("Harap tentukan nama file .svr");
            std::process::exit(1);
        }
        (args[1].as_str(), &args[2])
    } else {
        ("run", &args[1])
    };

    let isi_kode = match fs::read_to_string(nama_file) {
        Ok(isi) => isi,
        Err(_) => {
            eprintln!("Galat: Gagal membaca file '{}'", nama_file);
            std::process::exit(1);
        }
    };

    // Tahap 1: Lexer
    let mut lexer = Lexer::baru(&isi_kode);
    let tokens = match lexer.tokenisasi() {
        Ok(t) => t,
        Err(err) => keluar_dengan_galat(&err, &isi_kode),
    };

    if mode == "--token" {
        for t in &tokens {
            println!(
                "Baris {:02} | Kolom {:02} | {:?}",
                t.baris, t.kolom, t.jenis
            );
        }
        return;
    }

    // Tahap 2: Parser -> AST
    let mut parser = Parser::baru(tokens);
    let ast = match parser.urai_program() {
        Ok(p) => p,
        Err(err) => keluar_dengan_galat(&err, &isi_kode),
    };

    if mode == "--ast" {
        for node in &ast {
            println!("{:#?}", node);
        }
        return;
    }

    // Tahap 3: Evaluator (Eksekusi)
    let mut evaluator = Evaluator::baru();
    if let Err(err) = evaluator.jalankan(&ast) {
        keluar_dengan_galat(&err, &isi_kode);
    }
}
