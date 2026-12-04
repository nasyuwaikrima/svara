use crate::runtime::nilai::Nilai;
use std::cell::Cell;
use std::fs;
use std::fs::OpenOptions;
use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

/// Panggil fungsi bawaan inti. Mengembalikan `Ok(None)` bila nama tidak dikenal
/// supaya evaluator bisa melanjutkan ke modul atau fungsi pengguna.
pub fn panggil_bawaan(nama: &str, args: &[Nilai]) -> Result<Option<Nilai>, String> {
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
        "dorong" => {
            butuh(args, 2, "dorong")?;
            args[0].dorong(args[1].clone())?;
            Nilai::Kosong
        }
        "sisip" => {
            butuh(args, 3, "sisip")?;
            args[0].sisip(&args[1], args[2].clone())?;
            Nilai::Kosong
        }
        "hapus" => {
            butuh(args, 2, "hapus")?;
            args[0].hapus(&args[1])?
        }
        "kunci" => {
            butuh(args, 1, "kunci")?;
            match &args[0] {
                Nilai::Kamus(kamus) => {
                    let mut kunci: Vec<String> = kamus.borrow().keys().cloned().collect();
                    kunci.sort();
                    Nilai::daftar(kunci.into_iter().map(Nilai::teks).collect())
                }
                lain => {
                    return Err(format!(
                        "Galat Tipe: 'kunci' membutuhkan kamus, bukan '{}'",
                        lain.tipe()
                    ));
                }
            }
        }
        "nilai" => {
            butuh(args, 1, "nilai")?;
            match &args[0] {
                Nilai::Kamus(kamus) => {
                    let isi = kamus.borrow();
                    let mut kunci: Vec<&String> = isi.keys().collect();
                    kunci.sort();
                    Nilai::daftar(kunci.into_iter().map(|k| isi[k].clone()).collect())
                }
                lain => {
                    return Err(format!(
                        "Galat Tipe: 'nilai' membutuhkan kamus, bukan '{}'",
                        lain.tipe()
                    ));
                }
            }
        }
        "salin" => {
            butuh(args, 1, "salin")?;
            args[0].salin()?
        }
        "ada" => {
            butuh(args, 2, "ada")?;
            match &args[0] {
                Nilai::Daftar(daftar) => {
                    Nilai::Logika(daftar.borrow().iter().any(|item| item == &args[1]))
                }
                Nilai::Kamus(kamus) => {
                    let kunci = args[1].to_string();
                    Nilai::Logika(kamus.borrow().contains_key(&kunci))
                }
                Nilai::Teks(teks) => {
                    let sub = butuh_teks(&args[1], "ada")?;
                    Nilai::Logika(teks.contains(sub))
                }
                lain => {
                    return Err(format!(
                        "Galat Tipe: 'ada' membutuhkan daftar, kamus, atau teks, bukan '{}'",
                        lain.tipe()
                    ));
                }
            }
        }
        "rentang" => {
            if !(2..=3).contains(&args.len()) {
                return Err(format!(
                    "Galat Argumen: 'rentang' membutuhkan 2 atau 3 argumen, diberikan {}",
                    args.len()
                ));
            }
            let mulai = butuh_angka(&args[0], "rentang")?;
            let akhir = butuh_angka(&args[1], "rentang")?;
            let langkah = if args.len() == 3 {
                butuh_angka(&args[2], "rentang")?
            } else {
                1.0
            };
            if langkah == 0.0 {
                return Err("Galat Argumen: langkah 'rentang' tidak boleh nol".to_string());
            }

            let mut hasil = Vec::new();
            let mut nilai = mulai;
            while (langkah > 0.0 && nilai < akhir) || (langkah < 0.0 && nilai > akhir) {
                if hasil.len() >= 1_000_000 {
                    return Err(
                        "Galat Argumen: 'rentang' menghasilkan terlalu banyak item".to_string()
                    );
                }
                hasil.push(Nilai::Angka(nilai));
                nilai += langkah;
            }
            Nilai::daftar(hasil)
        }
        "urutkan" => {
            butuh(args, 1, "urutkan")?;
            let isi = match &args[0] {
                Nilai::Daftar(daftar) => daftar.borrow().clone(),
                lain => {
                    return Err(format!(
                        "Galat Tipe: 'urutkan' membutuhkan daftar, bukan '{}'",
                        lain.tipe()
                    ));
                }
            };

            if isi.iter().all(|nilai| matches!(nilai, Nilai::Angka(_))) {
                let mut angka: Vec<f64> = isi
                    .iter()
                    .map(|nilai| match nilai {
                        Nilai::Angka(n) => *n,
                        _ => unreachable!(),
                    })
                    .collect();
                angka.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
                Nilai::daftar(angka.into_iter().map(Nilai::Angka).collect())
            } else if isi.iter().all(|nilai| matches!(nilai, Nilai::Teks(_))) {
                let mut teks: Vec<String> = isi
                    .iter()
                    .map(|nilai| match nilai {
                        Nilai::Teks(s) => s.to_string(),
                        _ => unreachable!(),
                    })
                    .collect();
                teks.sort();
                Nilai::daftar(teks.into_iter().map(Nilai::teks).collect())
            } else {
                return Err(
                    "Galat Tipe: 'urutkan' hanya mendukung daftar angka atau daftar teks"
                        .to_string(),
                );
            }
        }
        "balik" => {
            butuh(args, 1, "balik")?;
            match &args[0] {
                Nilai::Daftar(daftar) => {
                    let mut isi = daftar.borrow().clone();
                    isi.reverse();
                    Nilai::daftar(isi)
                }
                Nilai::Teks(teks) => Nilai::teks(teks.chars().rev().collect::<String>()),
                lain => {
                    return Err(format!(
                        "Galat Tipe: 'balik' membutuhkan daftar atau teks, bukan '{}'",
                        lain.tipe()
                    ));
                }
            }
        }
        "jumlah" => {
            butuh(args, 1, "jumlah")?;
            let isi = butuh_daftar_angka(&args[0], "jumlah")?;
            Nilai::Angka(isi.iter().sum())
        }
        "rata_rata" => {
            butuh(args, 1, "rata_rata")?;
            let isi = butuh_daftar_angka(&args[0], "rata_rata")?;
            if isi.is_empty() {
                return Err(
                    "Galat Argumen: 'rata_rata' membutuhkan daftar yang tidak kosong".to_string(),
                );
            }
            Nilai::Angka(isi.iter().sum::<f64>() / isi.len() as f64)
        }
        "potong" => {
            if !(2..=3).contains(&args.len()) {
                return Err(format!(
                    "Galat Argumen: 'potong' membutuhkan 2 atau 3 argumen, diberikan {}",
                    args.len()
                ));
            }

            match &args[0] {
                Nilai::Teks(teks) => {
                    let karakter: Vec<char> = teks.chars().collect();
                    let (mulai, akhir) = rentang_potong(&args[1..], karakter.len(), "potong")?;
                    Nilai::teks(karakter[mulai..akhir].iter().collect::<String>())
                }
                Nilai::Daftar(daftar) => {
                    let isi = daftar.borrow();
                    let (mulai, akhir) = rentang_potong(&args[1..], isi.len(), "potong")?;
                    Nilai::daftar(isi[mulai..akhir].to_vec())
                }
                lain => {
                    return Err(format!(
                        "Galat Tipe: 'potong' membutuhkan teks atau daftar, bukan '{}'",
                        lain.tipe()
                    ));
                }
            }
        }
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

pub fn jalankan_server_http<F>(port: u16, mut tangani_request: F) -> Result<(), String>
where
    F: FnMut(String, String) -> Result<String, String>,
{
    let alamat = format!("0.0.0.0:{}", port);
    let listener =
        TcpListener::bind(&alamat).map_err(|e| format!("Gagal membuka port {}: {}", port, e))?;

    println!("⚡ Server Svara HTTP aktif di http://0.0.0.0:{}", port);

    for stream in listener.incoming() {
        match stream {
            Ok(mut stream) => {
                let mut reader = BufReader::new(&stream);
                let mut baris_pertama = String::new();
                if reader.read_line(&mut baris_pertama).is_ok() {
                    let bagian: Vec<&str> = baris_pertama.split_whitespace().collect();
                    let metode = bagian.first().unwrap_or(&"GET").to_string();
                    let jalur = bagian.get(1).unwrap_or(&"/").to_string();

                    let body_respons = tangani_request(metode, jalur)?;
                    let respons_http = format!(
                        "HTTP/1.1 200 OK\r\nContent-Type: text/plain; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                        body_respons.len(),
                        body_respons
                    );
                    let _ = stream.write_all(respons_http.as_bytes());
                }
            }
            Err(e) => eprintln!("Galat koneksi masuk: {}", e),
        }
    }
    Ok(())
}

/// Tulis satu baris ke stdout. Menutup pipe pembaca (misalnya `| head`) adalah
/// kondisi normal di Unix, jadi program keluar dengan tenang alih-alih panic.
pub fn tulis_stdout(teks: &str) -> Result<(), String> {
    let stdout = std::io::stdout();
    let mut kunci = stdout.lock();
    match writeln!(kunci, "{}", teks) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::BrokenPipe => std::process::exit(0),
        Err(e) => Err(format!("Galat IO: gagal menulis ke stdout: {}", e)),
    }
}

fn tulis_stdout_tanpa_baris(teks: &str) -> Result<(), String> {
    let stdout = std::io::stdout();
    let mut kunci = stdout.lock();
    match write!(kunci, "{}", teks) {
        Ok(()) => {}
        Err(e) if e.kind() == std::io::ErrorKind::BrokenPipe => std::process::exit(0),
        Err(e) => return Err(format!("Galat IO: gagal menulis ke stdout: {}", e)),
    }
    match kunci.flush() {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::BrokenPipe => std::process::exit(0),
        Err(e) => Err(format!("Galat IO: gagal menulis prompt: {}", e)),
    }
}

fn butuh(args: &[Nilai], jumlah: usize, nama: &str) -> Result<(), String> {
    if args.len() != jumlah {
        return Err(format!(
            "Galat Argumen: '{}' membutuhkan {} argumen, diberikan {}",
            nama,
            jumlah,
            args.len()
        ));
    }
    Ok(())
}

fn butuh_teks<'a>(nilai: &'a Nilai, nama: &str) -> Result<&'a str, String> {
    match nilai {
        Nilai::Teks(teks) => Ok(teks),
        lain => Err(format!(
            "Galat Tipe: '{}' membutuhkan teks, bukan '{}'",
            nama,
            lain.tipe()
        )),
    }
}

fn butuh_angka(nilai: &Nilai, nama: &str) -> Result<f64, String> {
    match nilai {
        Nilai::Angka(angka) => Ok(*angka),
        lain => Err(format!(
            "Galat Tipe: '{}' membutuhkan angka, bukan '{}'",
            nama,
            lain.tipe()
        )),
    }
}

fn butuh_daftar_angka(nilai: &Nilai, nama: &str) -> Result<Vec<f64>, String> {
    match nilai {
        Nilai::Daftar(daftar) => daftar
            .borrow()
            .iter()
            .map(|item| match item {
                Nilai::Angka(angka) => Ok(*angka),
                lain => Err(format!(
                    "Galat Tipe: '{}' hanya menerima daftar angka, ditemukan '{}'",
                    nama,
                    lain.tipe()
                )),
            })
            .collect(),
        lain => Err(format!(
            "Galat Tipe: '{}' membutuhkan daftar, bukan '{}'",
            nama,
            lain.tipe()
        )),
    }
}

fn rentang_potong(args: &[Nilai], panjang: usize, nama: &str) -> Result<(usize, usize), String> {
    let mulai = posisi_arg(&args[0], panjang, nama)?;
    let akhir = if args.len() == 2 {
        posisi_arg(&args[1], panjang, nama)?
    } else {
        panjang
    };

    if mulai > akhir {
        return Err(format!(
            "Galat Argumen: posisi mulai ({}) lebih besar dari posisi akhir ({})",
            mulai, akhir
        ));
    }

    Ok((mulai, akhir))
}

fn posisi_arg(nilai: &Nilai, panjang: usize, nama: &str) -> Result<usize, String> {
    let angka = butuh_angka(nilai, nama)?;
    if !angka.is_finite() || angka.fract() != 0.0 {
        return Err(format!(
            "Galat Argumen: posisi '{}' harus bilangan bulat",
            nama
        ));
    }

    let posisi = angka as i64;
    let posisi = if posisi < 0 {
        panjang as i64 + posisi
    } else {
        posisi
    };

    if posisi < 0 || posisi as usize > panjang {
        return Err(format!(
            "Galat Argumen: posisi {} di luar batas (panjang {})",
            angka, panjang
        ));
    }

    Ok(posisi as usize)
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
