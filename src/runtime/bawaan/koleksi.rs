use super::util::{
    butuh, butuh_angka, butuh_bulat, butuh_daftar, butuh_daftar_angka, butuh_teks, rentang_potong,
};
use crate::runtime::nilai::Nilai;
use std::collections::HashMap;

pub(super) fn panggil(nama: &str, args: &[Nilai]) -> Result<Option<Nilai>, String> {
    let hasil = match nama {
        "pertama" | "terakhir" => {
            butuh(args, 1, nama)?;
            let isi = butuh_daftar(&args[0], nama)?;
            let item = if nama == "pertama" {
                isi.first()
            } else {
                isi.last()
            };
            item.cloned().unwrap_or(Nilai::Kosong)
        }
        "maksimum" | "minimum" => {
            butuh(args, 1, nama)?;
            let isi = butuh_daftar_angka(&args[0], nama)?;
            let hasil = if nama == "maksimum" {
                isi.iter().copied().fold(f64::NEG_INFINITY, f64::max)
            } else {
                isi.iter().copied().fold(f64::INFINITY, f64::min)
            };
            if isi.is_empty() {
                return Err(format!(
                    "Galat Argumen: '{}' membutuhkan daftar yang tidak kosong",
                    nama
                ));
            }
            Nilai::Angka(hasil)
        }
        "unik" => {
            butuh(args, 1, "unik")?;
            let isi = butuh_daftar(&args[0], "unik")?;
            Nilai::daftar(unik(isi))
        }
        "ratakan" => {
            butuh(args, 1, "ratakan")?;
            let isi = butuh_daftar(&args[0], "ratakan")?;
            let mut hasil = Vec::new();
            ratakan_dalam(isi, 0, &mut hasil)?;
            Nilai::daftar(hasil)
        }
        "irisan" | "gabungan" | "selisih" => {
            butuh(args, 2, nama)?;
            let kiri = butuh_daftar(&args[0], nama)?;
            let kanan = butuh_daftar(&args[1], nama)?;
            let hasil: Vec<Nilai> = match nama {
                "irisan" => kiri
                    .into_iter()
                    .filter(|item| ada_dalam(&kanan, item))
                    .collect(),
                "gabungan" => kiri.into_iter().chain(kanan).collect(),
                _ => kiri
                    .into_iter()
                    .filter(|item| !ada_dalam(&kanan, item))
                    .collect(),
            };
            Nilai::daftar(unik(hasil))
        }
        "zip" => {
            butuh(args, 2, "zip")?;
            let kiri = butuh_daftar(&args[0], "zip")?;
            let kanan = butuh_daftar(&args[1], "zip")?;
            let hasil = kiri
                .into_iter()
                .zip(kanan)
                .map(|(a, b)| Nilai::daftar(vec![a, b]))
                .collect();
            Nilai::daftar(hasil)
        }
        "enumerasi" => {
            butuh(args, 1, "enumerasi")?;
            let isi = butuh_daftar(&args[0], "enumerasi")?;
            let hasil = isi
                .into_iter()
                .enumerate()
                .map(|(indeks, item)| Nilai::daftar(vec![Nilai::Angka(indeks as f64), item]))
                .collect();
            Nilai::daftar(hasil)
        }
        "ambil" | "buang" => {
            butuh(args, 2, nama)?;
            let isi = butuh_daftar(&args[0], nama)?;
            let jumlah = butuh_bulat(&args[1], nama)?;
            if jumlah < 0 {
                return Err(format!(
                    "Galat Argumen: jumlah '{}' tidak boleh negatif",
                    nama
                ));
            }
            let jumlah = (jumlah as usize).min(isi.len());
            let hasil = if nama == "ambil" {
                isi[..jumlah].to_vec()
            } else {
                isi[jumlah..].to_vec()
            };
            Nilai::daftar(hasil)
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
        "hapus_kunci" => {
            butuh(args, 2, "hapus_kunci")?;
            match &args[0] {
                Nilai::Kamus(kamus) => {
                    let kunci = args[1].to_string();
                    kamus.borrow_mut().remove(&kunci).unwrap_or(Nilai::Kosong)
                }
                lain => {
                    return Err(format!(
                        "Galat Tipe: 'hapus_kunci' membutuhkan kamus, bukan '{}'",
                        lain.tipe()
                    ));
                }
            }
        }
        "ambil_kunci" => {
            if !(2..=3).contains(&args.len()) {
                return Err(format!(
                    "Galat Argumen: 'ambil_kunci' membutuhkan 2 atau 3 argumen, diberikan {}",
                    args.len()
                ));
            }
            match &args[0] {
                Nilai::Kamus(kamus) => {
                    let kunci = args[1].to_string();
                    kamus
                        .borrow()
                        .get(&kunci)
                        .cloned()
                        .or_else(|| args.get(2).cloned())
                        .unwrap_or(Nilai::Kosong)
                }
                lain => {
                    return Err(format!(
                        "Galat Tipe: 'ambil_kunci' membutuhkan kamus, bukan '{}'",
                        lain.tipe()
                    ));
                }
            }
        }
        "gabung_kamus" => {
            butuh(args, 2, "gabung_kamus")?;
            match (&args[0], &args[1]) {
                (Nilai::Kamus(kiri), Nilai::Kamus(kanan)) => {
                    let mut hasil = kiri.borrow().clone();
                    for (kunci, nilai) in kanan.borrow().iter() {
                        hasil.insert(kunci.clone(), nilai.clone());
                    }
                    Nilai::kamus(hasil)
                }
                (kiri, _) if !matches!(kiri, Nilai::Kamus(_)) => {
                    return Err(format!(
                        "Galat Tipe: 'gabung_kamus' membutuhkan dua kamus, bukan '{}'",
                        kiri.tipe()
                    ));
                }
                (_, kanan) => {
                    return Err(format!(
                        "Galat Tipe: 'gabung_kamus' membutuhkan dua kamus, bukan '{}'",
                        kanan.tipe()
                    ));
                }
            }
        }
        "entri" => {
            butuh(args, 1, "entri")?;
            match &args[0] {
                Nilai::Kamus(kamus) => {
                    let isi = kamus.borrow();
                    let mut kunci: Vec<&String> = isi.keys().collect();
                    kunci.sort();
                    Nilai::daftar(
                        kunci
                            .into_iter()
                            .map(|kunci| {
                                Nilai::daftar(vec![Nilai::teks(kunci.clone()), isi[kunci].clone()])
                            })
                            .collect(),
                    )
                }
                lain => {
                    return Err(format!(
                        "Galat Tipe: 'entri' membutuhkan kamus, bukan '{}'",
                        lain.tipe()
                    ));
                }
            }
        }
        "dari_entri" => {
            butuh(args, 1, "dari_entri")?;
            let isi = butuh_daftar(&args[0], "dari_entri")?;
            let mut hasil = HashMap::new();
            for item in isi {
                let pasangan = match item {
                    Nilai::Daftar(pasangan) => pasangan.borrow().clone(),
                    lain => {
                        return Err(format!(
                            "Galat Tipe: 'dari_entri' membutuhkan daftar pasangan, ditemukan '{}'",
                            lain.tipe()
                        ));
                    }
                };
                if pasangan.len() != 2 {
                    return Err(
                        "Galat Argumen: setiap entri 'dari_entri' harus berisi 2 item".to_string(),
                    );
                }
                hasil.insert(pasangan[0].to_string(), pasangan[1].clone());
            }
            Nilai::kamus(hasil)
        }
        "partisi" => {
            butuh(args, 2, "partisi")?;
            let isi = butuh_daftar(&args[0], "partisi")?;
            let ukuran = butuh_bulat(&args[1], "partisi")?;
            if ukuran <= 0 {
                return Err(
                    "Galat Argumen: 'partisi' membutuhkan ukuran potongan positif".to_string(),
                );
            }
            let hasil = isi
                .chunks(ukuran as usize)
                .map(|bagian| Nilai::daftar(bagian.to_vec()))
                .collect();
            Nilai::daftar(hasil)
        }
        "frekuensi" => {
            butuh(args, 1, "frekuensi")?;
            let isi = butuh_daftar(&args[0], "frekuensi")?;
            let mut hitung: HashMap<String, f64> = HashMap::new();
            for item in isi {
                *hitung.entry(item.to_string()).or_insert(0.0) += 1.0;
            }
            Nilai::kamus(
                hitung
                    .into_iter()
                    .map(|(kunci, jumlah)| (kunci, Nilai::Angka(jumlah)))
                    .collect(),
            )
        }
        "indeks_semua" => {
            butuh(args, 2, "indeks_semua")?;
            let isi = butuh_daftar(&args[0], "indeks_semua")?;
            Nilai::daftar(
                isi.iter()
                    .enumerate()
                    .filter(|(_, item)| *item == &args[1])
                    .map(|(indeks, _)| Nilai::Angka(indeks as f64))
                    .collect(),
            )
        }
        "putar" => {
            butuh(args, 2, "putar")?;
            let isi = butuh_daftar(&args[0], "putar")?;
            let langkah = butuh_bulat(&args[1], "putar")?;
            if isi.is_empty() {
                Nilai::daftar(isi)
            } else {
                let panjang = isi.len() as i64;
                let geser = langkah.rem_euclid(panjang) as usize;
                let mut hasil = isi;
                hasil.rotate_left(geser);
                Nilai::daftar(hasil)
            }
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
            if !(1..=3).contains(&args.len()) {
                return Err(format!(
                    "Galat Argumen: 'rentang' membutuhkan 1 sampai 3 argumen, diberikan {}",
                    args.len()
                ));
            }
            let (mulai, akhir, langkah) = if args.len() == 1 {
                (0.0, butuh_angka(&args[0], "rentang")?, 1.0)
            } else {
                let mulai = butuh_angka(&args[0], "rentang")?;
                let akhir = butuh_angka(&args[1], "rentang")?;
                let langkah = if args.len() == 3 {
                    butuh_angka(&args[2], "rentang")?
                } else {
                    1.0
                };
                (mulai, akhir, langkah)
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
        _ => return Ok(None),
    };

    Ok(Some(hasil))
}

fn ada_dalam(isi: &[Nilai], item: &Nilai) -> bool {
    isi.iter().any(|lain| lain == item)
}

fn unik(isi: Vec<Nilai>) -> Vec<Nilai> {
    let mut hasil = Vec::new();
    for item in isi {
        if !ada_dalam(&hasil, &item) {
            hasil.push(item);
        }
    }
    hasil
}

fn ratakan_dalam(isi: Vec<Nilai>, kedalaman: usize, hasil: &mut Vec<Nilai>) -> Result<(), String> {
    if kedalaman > 64 {
        return Err("Galat Argumen: struktur 'ratakan' terlalu dalam atau bersiklus".to_string());
    }

    for item in isi {
        match item {
            Nilai::Daftar(daftar) => {
                ratakan_dalam(daftar.borrow().clone(), kedalaman + 1, hasil)?;
            }
            lain => hasil.push(lain),
        }
    }

    Ok(())
}
