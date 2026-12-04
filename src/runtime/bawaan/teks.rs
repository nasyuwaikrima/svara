use super::util::{butuh, butuh_teks};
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
        _ => return Ok(None),
    };

    Ok(Some(hasil))
}
