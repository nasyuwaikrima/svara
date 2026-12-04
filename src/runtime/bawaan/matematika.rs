use super::util::{butuh, butuh_angka};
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
        _ => return Ok(None),
    };

    Ok(Some(hasil))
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
