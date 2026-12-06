use super::util::{butuh, butuh_teks};
use crate::runtime::nilai::Nilai;
use std::collections::HashMap;
use std::fs;
use std::fs::OpenOptions;
use std::io::Write;
use std::path::Path;
use std::path::PathBuf;
use std::time::UNIX_EPOCH;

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
        "berkas_info" => {
            butuh(args, 1, "berkas_info")?;
            let jalur = butuh_teks(&args[0], "berkas_info")?;
            let jalur_path = Path::new(jalur);
            let metadata = fs::metadata(jalur_path);
            let mut info = HashMap::new();

            info.insert("jalur".to_string(), Nilai::teks(jalur));
            info.insert("ada".to_string(), Nilai::Logika(metadata.is_ok()));
            info.insert(
                "nama".to_string(),
                Nilai::teks(
                    jalur_path
                        .file_name()
                        .map(|nama| nama.to_string_lossy().to_string())
                        .unwrap_or_default(),
                ),
            );
            info.insert(
                "folder".to_string(),
                Nilai::teks(
                    jalur_path
                        .parent()
                        .map(|folder| folder.to_string_lossy().to_string())
                        .unwrap_or_default(),
                ),
            );
            info.insert(
                "ekstensi".to_string(),
                Nilai::teks(
                    jalur_path
                        .extension()
                        .map(|ekstensi| ekstensi.to_string_lossy().to_string())
                        .unwrap_or_default(),
                ),
            );

            if let Ok(metadata) = metadata {
                let jenis = if metadata.is_dir() {
                    "folder"
                } else if metadata.is_file() {
                    "berkas"
                } else {
                    "lainnya"
                };
                info.insert("jenis".to_string(), Nilai::teks(jenis));
                info.insert("ukuran".to_string(), Nilai::Angka(metadata.len() as f64));
                if let Ok(waktu) = metadata.modified()
                    && let Ok(durasi) = waktu.duration_since(UNIX_EPOCH)
                {
                    info.insert("waktu_ubah".to_string(), Nilai::Angka(durasi.as_secs_f64()));
                }
            }

            Ok(Some(Nilai::kamus(info)))
        }
        "berkas_buat_folder" => {
            butuh(args, 1, "berkas_buat_folder")?;
            let jalur = butuh_teks(&args[0], "berkas_buat_folder")?;
            fs::create_dir_all(jalur)
                .map_err(|e| format!("Gagal membuat folder '{}': {}", jalur, e))?;
            Ok(Some(Nilai::Logika(true)))
        }
        "berkas_hapus_folder" => {
            butuh(args, 1, "berkas_hapus_folder")?;
            let jalur = butuh_teks(&args[0], "berkas_hapus_folder")?;
            fs::remove_dir(jalur)
                .map_err(|e| format!("Gagal menghapus folder '{}': {}", jalur, e))?;
            Ok(Some(Nilai::Logika(true)))
        }
        "berkas_hapus_pohon" => {
            butuh(args, 1, "berkas_hapus_pohon")?;
            let jalur = butuh_teks(&args[0], "berkas_hapus_pohon")?;
            fs::remove_dir_all(jalur)
                .map_err(|e| format!("Gagal menghapus folder '{}': {}", jalur, e))?;
            Ok(Some(Nilai::Logika(true)))
        }
        "berkas_salin" => {
            butuh(args, 2, "berkas_salin")?;
            let dari = butuh_teks(&args[0], "berkas_salin")?;
            let ke = butuh_teks(&args[1], "berkas_salin")?;
            fs::copy(dari, ke)
                .map_err(|e| format!("Gagal menyalin '{}' ke '{}': {}", dari, ke, e))?;
            Ok(Some(Nilai::Logika(true)))
        }
        "berkas_pindah" => {
            butuh(args, 2, "berkas_pindah")?;
            let dari = butuh_teks(&args[0], "berkas_pindah")?;
            let ke = butuh_teks(&args[1], "berkas_pindah")?;
            fs::rename(dari, ke)
                .map_err(|e| format!("Gagal memindahkan '{}' ke '{}': {}", dari, ke, e))?;
            Ok(Some(Nilai::Logika(true)))
        }
        "berkas_nama" => {
            butuh(args, 1, "berkas_nama")?;
            let jalur = butuh_teks(&args[0], "berkas_nama")?;
            Ok(Some(Nilai::teks(
                Path::new(jalur)
                    .file_name()
                    .map(|nama| nama.to_string_lossy().to_string())
                    .unwrap_or_default(),
            )))
        }
        "berkas_folder" => {
            butuh(args, 1, "berkas_folder")?;
            let jalur = butuh_teks(&args[0], "berkas_folder")?;
            Ok(Some(Nilai::teks(
                Path::new(jalur)
                    .parent()
                    .map(|folder| folder.to_string_lossy().to_string())
                    .unwrap_or_default(),
            )))
        }
        "berkas_ekstensi" => {
            butuh(args, 1, "berkas_ekstensi")?;
            let jalur = butuh_teks(&args[0], "berkas_ekstensi")?;
            Ok(Some(Nilai::teks(
                Path::new(jalur)
                    .extension()
                    .map(|ekstensi| ekstensi.to_string_lossy().to_string())
                    .unwrap_or_default(),
            )))
        }
        "berkas_gabung" => {
            if args.is_empty() {
                return Err(
                    "Galat Argumen: 'berkas_gabung' membutuhkan minimal 1 argumen".to_string(),
                );
            }
            let mut jalur = PathBuf::new();
            for bagian in args {
                jalur.push(butuh_teks(bagian, "berkas_gabung")?);
            }
            Ok(Some(Nilai::teks(jalur.to_string_lossy().to_string())))
        }
        _ => Ok(None),
    }
}
