mod lexer;
mod token;

use lexer::Lexer;
use std::env;
use std::fs;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Penggunaan: svara [--token] <nama_file.svr>");
        return;
    }

    let (mode_token, nama_file) = if args[1] == "--token" {
        if args.len() < 3 {
            eprintln!("Harap tentukan nama file .svr");
            return;
        }
        (true, &args[2])
    } else {
        (false, &args[1])
    };

    let isi_kode = match fs::read_to_string(nama_file) {
        Ok(isi) => isi,
        Err(_) => {
            eprintln!("Galat: Gagal membaca file '{}'", nama_file);
            return;
        }
    };

    let mut lexer = Lexer::baru(&isi_kode);
    match lexer.tokenisasi() {
        Ok(tokens) => {
            if mode_token {
                for t in &tokens {
                    println!("Baris {:02} | {:?}", t.baris, t.jenis);
                }
            } else {
                println!("Lexer sukses memindai {} token dari '{}'.", tokens.len(), nama_file);
                println!("Gunakan 'cargo run -- --token {}' untuk melihat daftar token.", nama_file);
            }
        }
        Err(pesan_galat) => {
            eprintln!("{}", pesan_galat);
        }
    }
}
