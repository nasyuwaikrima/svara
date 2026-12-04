use std::collections::HashMap;
use std::env;
use std::fs;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Penggunaan: svara <nama_file.svr>");
        return;
    }

    let nama_file = &args[1];
    let isi_kode = fs::read_to_string(nama_file)
        .expect("Gagal membaca file! Pastikan file .svr ada.");

    let mut memori: HashMap<String, String> = HashMap::new();

    for (nomor_baris, baris) in isi_kode.lines().enumerate() {
        let baris = baris.trim();

        if baris.is_empty() || baris.starts_with("//") {
            continue;
        }

        if baris.starts_with("tetap ") {
            let sisa = &baris[6..];
            if let Some((kunci, nilai)) = sisa.split_once('=') {
                let nama_var = kunci.trim().to_string();
                let nilai_bersih = nilai.trim().trim_matches('"').to_string();
                memori.insert(nama_var, nilai_bersih);
            } else {
                eprintln!("Galat di baris {}: Sintaks 'tetap' harus pakai '='", nomor_baris + 1);
                return;
            }
        } else if baris.starts_with("cetak(") && baris.ends_with(')') {
            let dalam_kurung = &baris[6..baris.len() - 1].trim();

            if dalam_kurung.starts_with('"') && dalam_kurung.ends_with('"') {
                println!("{}", dalam_kurung.trim_matches('"'));
            } else if let Some(isi_var) = memori.get(*dalam_kurung) {
                println!("{}", isi_var);
            } else {
                eprintln!(
                    "Galat di baris {}: Variabel '{}' belum dideklarasikan!",
                    nomor_baris + 1,
                    dalam_kurung
                );
                return;
            }
        } else {
            eprintln!("Galat di baris {}: Perintah tidak dikenal -> '{}'", nomor_baris + 1, baris);
            return;
        }
    }
}
