//! Bawaan yang menjembatani Svara dengan proses dan sistem operasi.

use super::util::{butuh, butuh_bulat, butuh_teks};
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
        _ => return Ok(None),
    };

    Ok(Some(hasil))
}
