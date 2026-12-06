use super::util::{butuh, butuh_bulat, butuh_teks};
use crate::runtime::nilai::Nilai;

pub(super) fn panggil(nama: &str, args: &[Nilai]) -> Result<Option<Nilai>, String> {
    let hasil = match nama {
        "pisah" => {
            butuh(args, 2, "pisah")?;
            let teks = butuh_teks(&args[0], "pisah")?;
            let pemisah = butuh_teks(&args[1], "pisah")?;
            let bagian = if pemisah.is_empty() {
                teks.chars().map(|c| c.to_string()).collect::<Vec<_>>()
            } else {
                teks.split(pemisah).map(str::to_string).collect()
            };
            Nilai::daftar(bagian.into_iter().map(Nilai::teks).collect())
        }
        "gabung" => {
            butuh(args, 2, "gabung")?;
            let pemisah = butuh_teks(&args[1], "gabung")?;
            match &args[0] {
                Nilai::Daftar(daftar) => {
                    let bagian: Vec<String> =
                        daftar.borrow().iter().map(|v| v.to_string()).collect();
                    Nilai::teks(bagian.join(pemisah))
                }
                lain => {
                    return Err(format!(
                        "Galat Tipe: 'gabung' membutuhkan daftar, bukan '{}'",
                        lain.tipe()
                    ));
                }
            }
        }
        "ganti" => {
            butuh(args, 3, "ganti")?;
            let teks = butuh_teks(&args[0], "ganti")?;
            let lama = butuh_teks(&args[1], "ganti")?;
            let baru = butuh_teks(&args[2], "ganti")?;
            Nilai::teks(teks.replace(lama, baru))
        }
        "cari" => {
            butuh(args, 2, "cari")?;
            match &args[0] {
                Nilai::Teks(teks) => {
                    let sub = butuh_teks(&args[1], "cari")?;
                    match teks.find(sub) {
                        Some(byte) => Nilai::Angka(teks[..byte].chars().count() as f64),
                        None => Nilai::Angka(-1.0),
                    }
                }
                Nilai::Daftar(daftar) => {
                    let posisi = daftar.borrow().iter().position(|item| item == &args[1]);
                    Nilai::Angka(posisi.map_or(-1.0, |p| p as f64))
                }
                lain => {
                    return Err(format!(
                        "Galat Tipe: 'cari' membutuhkan teks atau daftar, bukan '{}'",
                        lain.tipe()
                    ));
                }
            }
        }
        "berisi" => {
            butuh(args, 2, "berisi")?;
            let teks = butuh_teks(&args[0], "berisi")?;
            let sub = butuh_teks(&args[1], "berisi")?;
            Nilai::Logika(teks.contains(sub))
        }
        "mulai_dengan" => {
            butuh(args, 2, "mulai_dengan")?;
            let teks = butuh_teks(&args[0], "mulai_dengan")?;
            let awalan = butuh_teks(&args[1], "mulai_dengan")?;
            Nilai::Logika(teks.starts_with(awalan))
        }
        "berakhir_dengan" => {
            butuh(args, 2, "berakhir_dengan")?;
            let teks = butuh_teks(&args[0], "berakhir_dengan")?;
            let akhiran = butuh_teks(&args[1], "berakhir_dengan")?;
            Nilai::Logika(teks.ends_with(akhiran))
        }
        "pangkas" => {
            butuh(args, 1, "pangkas")?;
            Nilai::teks(butuh_teks(&args[0], "pangkas")?.trim())
        }
        "huruf_besar" => {
            butuh(args, 1, "huruf_besar")?;
            Nilai::teks(butuh_teks(&args[0], "huruf_besar")?.to_uppercase())
        }
        "huruf_kecil" => {
            butuh(args, 1, "huruf_kecil")?;
            Nilai::teks(butuh_teks(&args[0], "huruf_kecil")?.to_lowercase())
        }
        "kapital" => {
            butuh(args, 1, "kapital")?;
            Nilai::teks(kapital(butuh_teks(&args[0], "kapital")?))
        }
        "judul" => {
            butuh(args, 1, "judul")?;
            Nilai::teks(judul(butuh_teks(&args[0], "judul")?))
        }
        "ulangi" => {
            butuh(args, 2, "ulangi")?;
            let teks = butuh_teks(&args[0], "ulangi")?;
            let jumlah = butuh_bulat(&args[1], "ulangi")?;
            if jumlah < 0 {
                return Err("Galat Argumen: jumlah 'ulangi' tidak boleh negatif".to_string());
            }
            if jumlah > 1_000_000 {
                return Err("Galat Argumen: hasil 'ulangi' terlalu besar".to_string());
            }
            Nilai::teks(teks.repeat(jumlah as usize))
        }
        "hitung" => {
            butuh(args, 2, "hitung")?;
            let teks = butuh_teks(&args[0], "hitung")?;
            let sub = butuh_teks(&args[1], "hitung")?;
            if sub.is_empty() {
                Nilai::Angka(0.0)
            } else {
                Nilai::Angka(teks.match_indices(sub).count() as f64)
            }
        }
        "ganti_sekali" => {
            butuh(args, 3, "ganti_sekali")?;
            let teks = butuh_teks(&args[0], "ganti_sekali")?;
            let lama = butuh_teks(&args[1], "ganti_sekali")?;
            let baru = butuh_teks(&args[2], "ganti_sekali")?;
            Nilai::teks(teks.replacen(lama, baru, 1))
        }
        "pad_kiri" | "pad_kanan" => {
            if !(2..=3).contains(&args.len()) {
                return Err(format!(
                    "Galat Argumen: '{}' membutuhkan 2 atau 3 argumen, diberikan {}",
                    nama,
                    args.len()
                ));
            }
            let teks = butuh_teks(&args[0], nama)?;
            let lebar = butuh_bulat(&args[1], nama)?;
            if lebar < 0 {
                return Err(format!(
                    "Galat Argumen: lebar '{}' tidak boleh negatif",
                    nama
                ));
            }
            let isi = if args.len() == 3 {
                let isi = butuh_teks(&args[2], nama)?;
                isi.chars()
                    .next()
                    .ok_or_else(|| format!("Galat Argumen: isian '{}' tidak boleh kosong", nama))?
            } else {
                ' '
            };
            let hasil = pad(teks, lebar as usize, isi, nama == "pad_kiri");
            Nilai::teks(hasil)
        }
        "potong_kiri" => {
            butuh(args, 1, "potong_kiri")?;
            Nilai::teks(butuh_teks(&args[0], "potong_kiri")?.trim_start())
        }
        "potong_kanan" => {
            butuh(args, 1, "potong_kanan")?;
            Nilai::teks(butuh_teks(&args[0], "potong_kanan")?.trim_end())
        }
        "pecah_baris" => {
            butuh(args, 1, "pecah_baris")?;
            let teks = butuh_teks(&args[0], "pecah_baris")?;
            Nilai::daftar(teks.lines().map(Nilai::teks).collect())
        }
        "kode_karakter" => {
            butuh(args, 1, "kode_karakter")?;
            let teks = butuh_teks(&args[0], "kode_karakter")?;
            match teks.chars().next() {
                Some(c) => Nilai::Angka(c as u32 as f64),
                None => Nilai::Angka(-1.0),
            }
        }
        "karakter" => {
            butuh(args, 1, "karakter")?;
            let kode = butuh_bulat(&args[0], "karakter")?;
            if !(0..=0x10FFFF).contains(&kode) {
                return Err(format!(
                    "Galat Argumen: kode karakter {} di luar jangkauan Unicode",
                    kode
                ));
            }
            let c = char::from_u32(kode as u32).ok_or_else(|| {
                format!(
                    "Galat Argumen: kode {} bukan karakter Unicode yang valid",
                    kode
                )
            })?;
            Nilai::teks(c.to_string())
        }
        _ => return Ok(None),
    };

    Ok(Some(hasil))
}

fn kapital(teks: &str) -> String {
    let mut karakter = teks.chars();
    match karakter.next() {
        Some(pertama) => pertama.to_uppercase().chain(karakter).collect::<String>(),
        None => String::new(),
    }
}

fn judul(teks: &str) -> String {
    teks.split(' ')
        .map(|kata| {
            let mut karakter = kata.chars();
            match karakter.next() {
                Some(pertama) => pertama
                    .to_uppercase()
                    .chain(karakter.as_str().to_lowercase().chars())
                    .collect::<String>(),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn pad(teks: &str, lebar: usize, isi: char, kiri: bool) -> String {
    let panjang = teks.chars().count();
    if panjang >= lebar {
        return teks.to_string();
    }

    let tambahan: String = std::iter::repeat_n(isi, lebar - panjang).collect();
    if kiri {
        tambahan + teks
    } else {
        teks.to_string() + &tambahan
    }
}
