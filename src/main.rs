mod stdlib;
mod ast;
mod evaluator;
mod lexer;
mod parser;
mod token;

use evaluator::Evaluator;
use lexer::Lexer;
use parser::Parser;
use std::env;
use std::fs;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Penggunaan: svara [--token | --ast] <nama_file.svr>");
        return;
    }

    let (mode, nama_file) = if args[1].starts_with("--") {
        if args.len() < 3 {
            eprintln!("Harap tentukan nama file .svr");
            return;
        }
        (args[1].as_str(), &args[2])
    } else {
        ("run", &args[1])
    };

    let isi_kode = match fs::read_to_string(nama_file) {
        Ok(isi) => isi,
        Err(_) => {
            eprintln!("Galat: Gagal membaca file '{}'", nama_file);
            return;
        }
    };

    // Tahap 1: Lexer
    let mut lexer = Lexer::baru(&isi_kode);
    let tokens = match lexer.tokenisasi() {
        Ok(t) => t,
        Err(err) => {
            eprintln!("{}", err);
            return;
        }
    };

    if mode == "--token" {
        for t in &tokens {
            println!("Baris {:02} | {:?}", t.baris, t.jenis);
        }
        return;
    }

    // Tahap 2: Parser -> AST
    let mut parser = Parser::baru(tokens);
    let ast = match parser.urai_program() {
        Ok(p) => p,
        Err(err) => {
            eprintln!("{}", err);
            return;
        }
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
        eprintln!("{}", err);
    }
}
