use super::io::{tulis_stdout, tulis_stdout_tanpa_baris};
use super::util::{butuh, butuh_teks};
use crate::runtime::nilai::Nilai;

pub(super) fn panggil(nama: &str, args: &[Nilai]) -> Result<Option<Nilai>, String> {
    let hasil = match nama {
        "cetak" => {
            let bagian: Vec<String> = args.iter().map(|nilai| nilai.to_string()).collect();
            tulis_stdout(&bagian.join(" "))?;
            Nilai::Kosong
        }
        "masukan" => {
            if args.len() > 1 {
                return Err(format!(
                    "Galat Argumen: 'masukan' menerima paling banyak 1 argumen, diberikan {}",
                    args.len()
                ));
            }
            if let Some(prompt) = args.first() {
                tulis_stdout_tanpa_baris(&prompt.to_string())?;
            }
            let mut baris = String::new();
            let dibaca = std::io::stdin()
                .read_line(&mut baris)
                .map_err(|e| format!("Galat IO: gagal membaca masukan: {}", e))?;
            if dibaca == 0 {
                Nilai::Kosong
            } else {
                Nilai::teks(baris.trim_end_matches(['\n', '\r']))
            }
        }
        "panjang" => {
            butuh(args, 1, "panjang")?;
            Nilai::Angka(args[0].panjang()? as f64)
        }
        "tipe" => {
            butuh(args, 1, "tipe")?;
            Nilai::teks(args[0].tipe())
        }
        "ke_teks" => {
            butuh(args, 1, "ke_teks")?;
            Nilai::teks(args[0].to_string())
        }
        "ke_angka" => {
            butuh(args, 1, "ke_angka")?;
            let angka = match &args[0] {
                Nilai::Angka(n) => *n,
                Nilai::Teks(teks) => teks
                    .trim()
                    .parse::<f64>()
                    .map_err(|_| format!("Galat Konversi: '{}' bukan angka yang valid", teks))?,
                lain => {
                    return Err(format!(
                        "Galat Tipe: 'ke_angka' tidak bisa mengonversi tipe '{}'",
                        lain.tipe()
                    ));
                }
            };
            Nilai::Angka(angka)
        }
        "ke_logika" => {
            butuh(args, 1, "ke_logika")?;
            let logika = match &args[0] {
                Nilai::Logika(b) => *b,
                Nilai::Teks(teks) if teks.eq_ignore_ascii_case("benar") => true,
                Nilai::Teks(teks) if teks.eq_ignore_ascii_case("salah") => false,
                lain => {
                    return Err(format!(
                        "Galat Konversi: '{}' tidak bisa diubah menjadi logika",
                        lain
                    ));
                }
            };
            Nilai::Logika(logika)
        }
        "tegaskan" => {
            butuh(args, 2, "tegaskan")?;
            match &args[0] {
                Nilai::Logika(true) => Nilai::Kosong,
                Nilai::Logika(false) => {
                    return Err(butuh_teks(&args[1], "tegaskan")?.to_string());
                }
                lain => {
                    return Err(format!(
                        "Galat Tipe: argumen pertama 'tegaskan' harus logika, bukan '{}'",
                        lain.tipe()
                    ));
                }
            }
        }
        "tegaskan_sama" => {
            if !(2..=3).contains(&args.len()) {
                return Err(format!(
                    "Galat Argumen: 'tegaskan_sama' membutuhkan 2 atau 3 argumen, diberikan {}",
                    args.len()
                ));
            }
            if args[0] == args[1] {
                Nilai::Kosong
            } else {
                let pesan = match args.get(2) {
                    Some(pesan) => butuh_teks(pesan, "tegaskan_sama")?.to_string(),
                    None => format!(
                        "Nilai tidak sama: '{}' != '{}'",
                        args[0].representasi(),
                        args[1].representasi()
                    ),
                };
                return Err(pesan);
            }
        }
        "tegaskan_isi" => {
            if !(1..=2).contains(&args.len()) {
                return Err(format!(
                    "Galat Argumen: 'tegaskan_isi' membutuhkan 1 atau 2 argumen, diberikan {}",
                    args.len()
                ));
            }
            let kosong = match &args[0] {
                Nilai::Kosong => true,
                Nilai::Teks(teks) => teks.is_empty(),
                Nilai::Daftar(daftar) => daftar.borrow().is_empty(),
                Nilai::Kamus(kamus) => kamus.borrow().is_empty(),
                _ => false,
            };
            if kosong {
                let pesan = match args.get(1) {
                    Some(pesan) => butuh_teks(pesan, "tegaskan_isi")?.to_string(),
                    None => "Nilai kosong padahal seharusnya berisi".to_string(),
                };
                return Err(pesan);
            }
            Nilai::Kosong
        }
        _ => return Ok(None),
    };

    Ok(Some(hasil))
}
