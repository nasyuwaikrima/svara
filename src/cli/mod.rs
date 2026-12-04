use crate::bahasa::lexer::Lexer;
use crate::bahasa::parser::Parser;
use crate::diagnostik::Galat;
use crate::runtime::evaluator::Evaluator;
use std::fs;
use std::io::{self, BufRead, IsTerminal, Read, Write};
use std::path::{Path, PathBuf};

const VERSI: &str = env!("CARGO_PKG_VERSION");

pub fn jalankan() {
    let args: Vec<String> = std::env::args().skip(1).collect();

    if args.is_empty() {
        if io::stdin().is_terminal() {
            repl();
        } else {
            let mut sumber = String::new();
            if let Err(e) = io::stdin().read_to_string(&mut sumber) {
                eprintln!("Galat: gagal membaca stdin: {}", e);
                std::process::exit(1);
            }
            jalankan_berkas(&sumber, None);
        }
        return;
    }

    match args[0].as_str() {
        "-h" | "--help" => cetak_bantuan(),
        "-V" | "--version" => println!("Svara {}", VERSI),
        "repl" => repl(),
        "--token" | "--ast" => {
            if args.len() < 2 {
                eprintln!("Galat: '{}' membutuhkan nama berkas .svr", args[0]);
                std::process::exit(2);
            }
            let sumber = baca_berkas(&args[1]);
            if args[0] == "--token" {
                tampilkan_token(&sumber);
            } else {
                tampilkan_ast(&sumber);
            }
        }
        opsi if opsi.starts_with('-') => {
            eprintln!("Galat: opsi tidak dikenal '{}'", opsi);
            eprintln!("Jalankan 'svara --help' untuk melihat penggunaan.");
            std::process::exit(2);
        }
        berkas => {
            let sumber = baca_berkas(berkas);
            let dasar = Path::new(berkas)
                .parent()
                .map(Path::to_path_buf)
                .filter(|jalur| !jalur.as_os_str().is_empty());
            jalankan_berkas(&sumber, dasar);
        }
    }
}

fn baca_berkas(jalur: &str) -> String {
    match fs::read_to_string(jalur) {
        Ok(sumber) => sumber,
        Err(e) => {
            eprintln!("Galat: gagal membaca berkas '{}': {}", jalur, e);
            std::process::exit(1);
        }
    }
}

fn jalankan_berkas(sumber: &str, jalur_dasar: Option<PathBuf>) {
    let hasil = (|| -> Result<(), Galat> {
        let tokens = Lexer::baru(sumber).tokenisasi()?;
        let program = Parser::baru(tokens).urai_program()?;
        let mut evaluator = Evaluator::baru();
        if let Some(jalur) = jalur_dasar {
            evaluator.atur_jalur_dasar(jalur);
        }
        evaluator.jalankan(&program)
    })();

    if let Err(galat) = hasil {
        galat.cetak(sumber);
        std::process::exit(1);
    }
}

fn tampilkan_token(sumber: &str) {
    match Lexer::baru(sumber).tokenisasi() {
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

fn tampilkan_ast(sumber: &str) {
    let hasil = (|| -> Result<(), Galat> {
        let tokens = Lexer::baru(sumber).tokenisasi()?;
        let program = Parser::baru(tokens).urai_program()?;
        for pernyataan in &program {
            println!("{:#?}", pernyataan);
        }
        Ok(())
    })();

    if let Err(galat) = hasil {
        galat.cetak(sumber);
        std::process::exit(1);
    }
}

fn repl() {
    println!("Svara {} — REPL interaktif", VERSI);
    println!("Ketik :bantuan untuk bantuan, :keluar untuk keluar.");
    println!("Ekspresi yang diketik langsung akan ditampilkan hasilnya.\n");

    let stdin = io::stdin();
    let mut evaluator = Evaluator::baru();
    let mut buffer = String::new();

    loop {
        let prompt = if buffer.trim().is_empty() {
            "svara> "
        } else {
            "   ...> "
        };
        print!("{}", prompt);
        let _ = io::stdout().flush();

        let mut baris = String::new();
        let dibaca = stdin.lock().read_line(&mut baris).unwrap_or(0);

        if dibaca == 0 {
            if !buffer.trim().is_empty() {
                evaluasi_interaktif(&mut evaluator, &buffer);
            }
            println!();
            break;
        }

        if buffer.trim().is_empty() {
            match baris.trim() {
                ":keluar" | ":quit" | ":q" => break,
                ":bantuan" | ":help" => {
                    cetak_bantuan_repl();
                    continue;
                }
                "" => continue,
                _ => {}
            }
        }

        buffer.push_str(&baris);

        if seimbang(&buffer) {
            let sumber = std::mem::take(&mut buffer);
            if !sumber.trim().is_empty() {
                evaluasi_interaktif(&mut evaluator, &sumber);
            }
        }
    }
}

fn evaluasi_interaktif(evaluator: &mut Evaluator, sumber: &str) {
    let hasil = (|| -> Result<(), Galat> {
        let tokens = Lexer::baru(sumber).tokenisasi()?;
        let program = Parser::baru(tokens).urai_program()?;
        evaluator.jalankan_interaktif(&program)
    })();

    if let Err(galat) = hasil {
        galat.cetak(sumber);
    }
}

/// Deteksi apakah potongan REPL sudah lengkap (kurung/kurawal seimbang dan
/// tidak sedang berada di dalam string atau komentar).
fn seimbang(teks: &str) -> bool {
    let mut kurawal: i32 = 0;
    let mut siku: i32 = 0;
    let mut kurung: i32 = 0;
    let mut dalam_teks = false;
    let mut escape = false;
    let mut komentar_baris = false;
    let mut komentar_blok = false;
    let mut karakter = teks.chars().peekable();

    while let Some(c) = karakter.next() {
        if komentar_baris {
            if c == '\n' {
                komentar_baris = false;
            }
            continue;
        }

        if komentar_blok {
            if c == '*' && karakter.peek() == Some(&'/') {
                karakter.next();
                komentar_blok = false;
            }
            continue;
        }

        if dalam_teks {
            if escape {
                escape = false;
            } else if c == '\\' {
                escape = true;
            } else if c == '"' {
                dalam_teks = false;
            }
            continue;
        }

        match c {
            '"' => dalam_teks = true,
            '/' => match karakter.peek() {
                Some('/') => {
                    karakter.next();
                    komentar_baris = true;
                }
                Some('*') => {
                    karakter.next();
                    komentar_blok = true;
                }
                _ => {}
            },
            '{' => kurawal += 1,
            '}' => kurawal -= 1,
            '[' => siku += 1,
            ']' => siku -= 1,
            '(' => kurung += 1,
            ')' => kurung -= 1,
            _ => {}
        }
    }

    !dalam_teks && !komentar_blok && kurawal <= 0 && siku <= 0 && kurung <= 0
}

fn cetak_bantuan() {
    println!(
        "Svara {} — bahasa pemrograman dinamis berbahasa Indonesia\n\
         \n\
         Penggunaan:\n\
         \x20 svara <berkas.svr>        Jalankan berkas program\n\
         \x20 svara repl                Mulai REPL interaktif\n\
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

fn cetak_bantuan_repl() {
    println!(
        "Perintah REPL:\n\
         \x20 :bantuan   tampilkan bantuan ini\n\
         \x20 :keluar    keluar dari REPL (alias :quit, :q)\n\
         \n\
         Tips:\n\
         \x20 - ekspresi seperti 1 + 2 langsung menampilkan hasil\n\
         \x20 - deklarasi fungsi/variabel tetap tersimpan antar baris\n\
         \x20 - blok multi-baris otomatis menunggu kurung kurawal ditutup"
    );
}
