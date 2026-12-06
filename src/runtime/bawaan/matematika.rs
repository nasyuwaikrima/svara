use super::util::{butuh, butuh_angka, butuh_bulat, butuh_daftar};
use crate::runtime::nilai::Nilai;
use std::cell::Cell;
use std::time::{SystemTime, UNIX_EPOCH};

pub(super) fn panggil(nama: &str, args: &[Nilai]) -> Result<Option<Nilai>, String> {
    let hasil = match nama {
        "akar" => {
            butuh(args, 1, "akar")?;
            let angka = butuh_angka(&args[0], "akar")?;
            if angka < 0.0 {
                return Err("Galat Matematika: 'akar' tidak menerima angka negatif".to_string());
            }
            Nilai::Angka(angka.sqrt())
        }
        "pangkat" => {
            butuh(args, 2, "pangkat")?;
            Nilai::Angka(butuh_angka(&args[0], "pangkat")?.powf(butuh_angka(&args[1], "pangkat")?))
        }
        "bulat" => {
            butuh(args, 1, "bulat")?;
            Nilai::Angka(butuh_angka(&args[0], "bulat")?.round())
        }
        "lantai" => {
            butuh(args, 1, "lantai")?;
            Nilai::Angka(butuh_angka(&args[0], "lantai")?.floor())
        }
        "langit" => {
            butuh(args, 1, "langit")?;
            Nilai::Angka(butuh_angka(&args[0], "langit")?.ceil())
        }
        "mutlak" => {
            butuh(args, 1, "mutlak")?;
            Nilai::Angka(butuh_angka(&args[0], "mutlak")?.abs())
        }
        "min" => {
            butuh(args, 2, "min")?;
            Nilai::Angka(butuh_angka(&args[0], "min")?.min(butuh_angka(&args[1], "min")?))
        }
        "maks" => {
            butuh(args, 2, "maks")?;
            Nilai::Angka(butuh_angka(&args[0], "maks")?.max(butuh_angka(&args[1], "maks")?))
        }
        "acak" => {
            butuh(args, 0, "acak")?;
            Nilai::Angka(acak_pecahan())
        }
        "acak_bulat" => {
            butuh(args, 2, "acak_bulat")?;
            let bawah = butuh_angka(&args[0], "acak_bulat")?.floor();
            let atas = butuh_angka(&args[1], "acak_bulat")?.floor();
            if atas < bawah {
                return Err(
                    "Galat Argumen: batas atas 'acak_bulat' lebih kecil dari batas bawah"
                        .to_string(),
                );
            }
            let rentang = (atas - bawah + 1.0) as u64;
            Nilai::Angka(bawah + (acak_bulat_u64(rentang) as f64))
        }
        "waktu" => {
            butuh(args, 0, "waktu")?;
            let detik = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|durasi| durasi.as_secs_f64())
                .unwrap_or(0.0);
            Nilai::Angka(detik)
        }
        "waktu_mili" => {
            butuh(args, 0, "waktu_mili")?;
            let milidetik = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|durasi| durasi.as_millis() as f64)
                .unwrap_or(0.0);
            Nilai::Angka(milidetik)
        }
        "pi" => {
            butuh(args, 0, "pi")?;
            Nilai::Angka(std::f64::consts::PI)
        }
        "e" => {
            butuh(args, 0, "e")?;
            Nilai::Angka(std::f64::consts::E)
        }
        "log" => {
            if !(1..=2).contains(&args.len()) {
                return Err(format!(
                    "Galat Argumen: 'log' membutuhkan 1 atau 2 argumen, diberikan {}",
                    args.len()
                ));
            }
            let angka = butuh_angka(&args[0], "log")?;
            if angka <= 0.0 {
                return Err("Galat Matematika: 'log' membutuhkan angka positif".to_string());
            }
            let hasil = if args.len() == 2 {
                let basis = butuh_angka(&args[1], "log")?;
                if basis <= 0.0 || basis == 1.0 {
                    return Err(
                        "Galat Matematika: basis 'log' harus positif dan bukan 1".to_string()
                    );
                }
                angka.log(basis)
            } else {
                angka.ln()
            };
            Nilai::Angka(hasil)
        }
        "log10" => {
            butuh(args, 1, "log10")?;
            let angka = butuh_angka(&args[0], "log10")?;
            if angka <= 0.0 {
                return Err("Galat Matematika: 'log10' membutuhkan angka positif".to_string());
            }
            Nilai::Angka(angka.log10())
        }
        "eksp" => {
            butuh(args, 1, "eksp")?;
            Nilai::Angka(butuh_angka(&args[0], "eksp")?.exp())
        }
        "sin" | "cos" | "tan" | "asin" | "acos" | "atan" => {
            butuh(args, 1, nama)?;
            let angka = butuh_angka(&args[0], nama)?;
            let hasil = match nama {
                "sin" => angka.sin(),
                "cos" => angka.cos(),
                "tan" => angka.tan(),
                "asin" => angka.asin(),
                "acos" => angka.acos(),
                _ => angka.atan(),
            };
            Nilai::Angka(hasil)
        }
        "atan2" => {
            butuh(args, 2, "atan2")?;
            let y = butuh_angka(&args[0], "atan2")?;
            let x = butuh_angka(&args[1], "atan2")?;
            Nilai::Angka(y.atan2(x))
        }
        "ke_derajat" => {
            butuh(args, 1, "ke_derajat")?;
            Nilai::Angka(butuh_angka(&args[0], "ke_derajat")?.to_degrees())
        }
        "ke_radian" => {
            butuh(args, 1, "ke_radian")?;
            Nilai::Angka(butuh_angka(&args[0], "ke_radian")?.to_radians())
        }
        "faktorial" => {
            butuh(args, 1, "faktorial")?;
            let n = butuh_bulat(&args[0], "faktorial")?;
            if n < 0 {
                return Err(
                    "Galat Matematika: 'faktorial' tidak menerima angka negatif".to_string()
                );
            }
            if n > 170 {
                return Err(
                    "Galat Matematika: 'faktorial' terlalu besar (maksimal 170)".to_string()
                );
            }
            let mut hasil = 1.0;
            for i in 2..=n {
                hasil *= i as f64;
            }
            Nilai::Angka(hasil)
        }
        "gcd" | "lcm" => {
            butuh(args, 2, nama)?;
            let a = butuh_bulat(&args[0], nama)?;
            let b = butuh_bulat(&args[1], nama)?;
            let fpb = gcd(a, b);
            let hasil = if nama == "gcd" {
                fpb
            } else if fpb == 0 {
                0
            } else {
                (a / fpb).saturating_mul(b)
            };
            Nilai::Angka(hasil as f64)
        }
        "tanda" => {
            butuh(args, 1, "tanda")?;
            let angka = butuh_angka(&args[0], "tanda")?;
            Nilai::Angka(if angka > 0.0 {
                1.0
            } else if angka < 0.0 {
                -1.0
            } else {
                0.0
            })
        }
        "batasi" => {
            butuh(args, 3, "batasi")?;
            let angka = butuh_angka(&args[0], "batasi")?;
            let bawah = butuh_angka(&args[1], "batasi")?;
            let atas = butuh_angka(&args[2], "batasi")?;
            if bawah > atas {
                return Err(
                    "Galat Argumen: batas bawah 'batasi' lebih besar dari batas atas".to_string(),
                );
            }
            Nilai::Angka(angka.clamp(bawah, atas))
        }
        "pecahan" => {
            butuh(args, 1, "pecahan")?;
            Nilai::Angka(butuh_angka(&args[0], "pecahan")?.fract())
        }
        "acak_pilih" => {
            butuh(args, 1, "acak_pilih")?;
            let isi = butuh_daftar(&args[0], "acak_pilih")?;
            if isi.is_empty() {
                return Err(
                    "Galat Argumen: 'acak_pilih' membutuhkan daftar yang tidak kosong".to_string(),
                );
            }
            let indeks = acak_bulat_u64(isi.len() as u64) as usize;
            isi[indeks].clone()
        }
        _ => return Ok(None),
    };

    Ok(Some(hasil))
}

fn gcd(a: i64, b: i64) -> i64 {
    let mut a = a.unsigned_abs();
    let mut b = b.unsigned_abs();
    while b != 0 {
        let sisa = a % b;
        a = b;
        b = sisa;
    }
    a as i64
}

thread_local! {
    static RNG: Cell<u64> = Cell::new(seed_acak());
}

fn seed_acak() -> u64 {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|durasi| durasi.as_nanos() as u64)
        .unwrap_or(0x9E37_79B9_7F4A_7C15);
    nanos | 1
}

fn acak_bulat_u64(batas: u64) -> u64 {
    if batas == 0 {
        return 0;
    }

    RNG.with(|rng| {
        let mut x = rng.get();
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        rng.set(x);
        x % batas
    })
}

fn acak_pecahan() -> f64 {
    RNG.with(|rng| {
        let mut x = rng.get();
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        rng.set(x);
        (x >> 11) as f64 / ((1u64 << 53) as f64)
    })
}
