use super::util::butuh;
use crate::runtime::nilai::Nilai;
use std::fs;
use std::fs::OpenOptions;
use std::io::Write;
use std::path::Path;

pub fn jalankan_modul_berkas(nama_fungsi: &str, args: &[Nilai]) -> Result<Option<Nilai>, String> {
    match nama_fungsi {
        "berkas_tulis" => {
            butuh(args, 2, "berkas_tulis")?;
            let jalur = args[0].to_string();
            let isi = args[1].to_string();
            fs::write(&jalur, isi).map_err(|e| format!("Gagal menulis file '{}': {}", jalur, e))?;
            Ok(Some(Nilai::Logika(true)))
        }
        "berkas_tambah" => {
            butuh(args, 2, "berkas_tambah")?;
            let jalur = args[0].to_string();
            let isi = args[1].to_string();
            let mut berkas = OpenOptions::new()
                .create(true)
                .append(true)
                .open(&jalur)
                .map_err(|e| format!("Gagal membuka file '{}': {}", jalur, e))?;
            berkas
                .write_all(isi.as_bytes())
                .map_err(|e| format!("Gagal menambah isi file '{}': {}", jalur, e))?;
            Ok(Some(Nilai::Logika(true)))
        }
        "berkas_baca" => {
            butuh(args, 1, "berkas_baca")?;
            let jalur = args[0].to_string();
            let isi = fs::read_to_string(&jalur)
                .map_err(|e| format!("Gagal membaca file '{}': {}", jalur, e))?;
            Ok(Some(Nilai::teks(isi)))
        }
        "berkas_ada" => {
            butuh(args, 1, "berkas_ada")?;
            let jalur = args[0].to_string();
            Ok(Some(Nilai::Logika(Path::new(&jalur).exists())))
        }
        "berkas_hapus" => {
            butuh(args, 1, "berkas_hapus")?;
            let jalur = args[0].to_string();
            fs::remove_file(&jalur)
                .map_err(|e| format!("Gagal menghapus file '{}': {}", jalur, e))?;
            Ok(Some(Nilai::Logika(true)))
        }
        "berkas_daftar" => {
            butuh(args, 1, "berkas_daftar")?;
            let jalur = args[0].to_string();
            let mut nama: Vec<String> = fs::read_dir(&jalur)
                .map_err(|e| format!("Gagal membaca folder '{}': {}", jalur, e))?
                .filter_map(|entri| entri.ok())
                .map(|entri| entri.file_name().to_string_lossy().to_string())
                .collect();
            nama.sort();
            Ok(Some(Nilai::daftar(
                nama.into_iter().map(Nilai::teks).collect(),
            )))
        }
        _ => Ok(None),
    }
}
