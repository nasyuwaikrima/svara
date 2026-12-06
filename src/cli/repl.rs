//! REPL interaktif dengan state persisten.

use super::VERSI;
use crate::mesin::Mesin;
use std::io::{self, BufRead, Write};

pub(super) fn repl() {
    println!("Svara {} — REPL interaktif", VERSI);
    println!("Ketik :bantuan untuk bantuan, :keluar untuk keluar.");
    println!("Ekspresi yang diketik langsung akan ditampilkan hasilnya.\n");

    let stdin = io::stdin();
    let mut mesin = Mesin::baru();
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
                evaluasi_interaktif(&mut mesin, &buffer);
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
                evaluasi_interaktif(&mut mesin, &sumber);
            }
        }
    }
}

fn evaluasi_interaktif(mesin: &mut Mesin, sumber: &str) {
    if let Err(galat) = mesin.jalankan_interaktif(sumber) {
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
