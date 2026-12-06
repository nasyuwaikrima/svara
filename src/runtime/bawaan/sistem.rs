//! Bawaan yang menjembatani Svara dengan proses dan sistem operasi.

use super::util::{butuh, butuh_angka, butuh_bulat, butuh_teks};
use crate::runtime::nilai::Nilai;
use std::collections::HashMap;
use std::time::Duration;

pub(super) fn panggil(nama: &str, args: &[Nilai]) -> Result<Option<Nilai>, String> {
    let hasil = match nama {
        "lingkungan_ambil" => {
            if !(1..=2).contains(&args.len()) {
                return Err(format!(
                    "Galat Argumen: 'lingkungan_ambil' membutuhkan 1 atau 2 argumen, diberikan {}",
                    args.len()
                ));
            }
            let kunci = butuh_teks(&args[0], "lingkungan_ambil")?;
            match std::env::var(kunci) {
                Ok(nilai) => Nilai::teks(nilai),
                Err(_) => args.get(1).cloned().unwrap_or(Nilai::Kosong),
            }
        }
        "lingkungan_semua" => {
            butuh(args, 0, "lingkungan_semua")?;
            let mut isi = HashMap::new();
            for (kunci, nilai) in std::env::vars() {
                isi.insert(kunci, Nilai::teks(nilai));
            }
            Nilai::kamus(isi)
        }
        "tidur" => {
            butuh(args, 1, "tidur")?;
            let milidetik = butuh_bulat(&args[0], "tidur")?;
            if milidetik < 0 {
                return Err("Galat Argumen: 'tidur' tidak menerima durasi negatif".to_string());
            }
            std::thread::sleep(Duration::from_millis(milidetik as u64));
            Nilai::Kosong
        }
        "nama_os" => {
            butuh(args, 0, "nama_os")?;
            Nilai::teks(std::env::consts::OS)
        }
        "arsitektur" => {
            butuh(args, 0, "arsitektur")?;
            Nilai::teks(std::env::consts::ARCH)
        }
        "tanggal_utc" => {
            butuh(args, 1, "tanggal_utc")?;
            let detik = butuh_angka(&args[0], "tanggal_utc")?.floor() as i64;
            Nilai::kamus(tanggal_utc(detik))
        }
        _ => return Ok(None),
    };

    Ok(Some(hasil))
}

/// Ubah detik epoch menjadi komponen tanggal UTC tanpa dependensi kalender.
fn tanggal_utc(detik: i64) -> HashMap<String, Nilai> {
    const NAMA_HARI: [&str; 7] = [
        "Minggu", "Senin", "Selasa", "Rabu", "Kamis", "Jumat", "Sabtu",
    ];

    let hari = detik.div_euclid(86_400);
    let sisa = detik.rem_euclid(86_400);
    let jam = sisa / 3_600;
    let menit = (sisa % 3_600) / 60;
    let detik_dalam_menit = sisa % 60;

    let (tahun, bulan, tanggal) = tanggal_dari_hari(hari);
    let hari_minggu = (hari + 4).rem_euclid(7) as usize;
    let hari_tahun = hari - hari_dari_tanggal(tahun, 1, 1) + 1;
    let teks = format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z",
        tahun, bulan, tanggal, jam, menit, detik_dalam_menit
    );

    let mut hasil = HashMap::new();
    hasil.insert("tahun".to_string(), Nilai::Angka(tahun as f64));
    hasil.insert("bulan".to_string(), Nilai::Angka(bulan as f64));
    hasil.insert("hari".to_string(), Nilai::Angka(tanggal as f64));
    hasil.insert("jam".to_string(), Nilai::Angka(jam as f64));
    hasil.insert("menit".to_string(), Nilai::Angka(menit as f64));
    hasil.insert("detik".to_string(), Nilai::Angka(detik_dalam_menit as f64));
    hasil.insert(
        "hari_minggu".to_string(),
        Nilai::teks(NAMA_HARI[hari_minggu]),
    );
    hasil.insert("hari_tahun".to_string(), Nilai::Angka(hari_tahun as f64));
    hasil.insert("teks".to_string(), Nilai::teks(teks));
    hasil.insert("zona".to_string(), Nilai::teks("UTC"));
    hasil
}

/// Algoritma `civil_from_days` (Howard Hinnant) untuk kalender Gregorian.
fn tanggal_dari_hari(hari: i64) -> (i64, i64, i64) {
    let z = hari + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let tahun = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let tanggal = doy - (153 * mp + 2) / 5 + 1;
    let bulan = if mp < 10 { mp + 3 } else { mp - 9 };
    let tahun = tahun + i64::from(bulan <= 2);
    (tahun, bulan, tanggal)
}

/// Algoritma `days_from_civil` untuk jumlah hari sejak epoch Unix.
fn hari_dari_tanggal(tahun: i64, bulan: i64, tanggal: i64) -> i64 {
    let tahun = if bulan <= 2 { tahun - 1 } else { tahun };
    let era = tahun.div_euclid(400);
    let yoe = tahun - era * 400;
    let mp = if bulan > 2 { bulan - 3 } else { bulan + 9 };
    let doy = (153 * mp + 2) / 5 + tanggal - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}
