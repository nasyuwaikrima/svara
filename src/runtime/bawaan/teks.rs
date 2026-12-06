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
        "format" => {
            if args.is_empty() {
                return Err("Galat Argumen: 'format' membutuhkan teks template".to_string());
            }
            let template = butuh_teks(&args[0], "format")?;
            Nilai::teks(format_teks(template, &args[1..])?)
        }
        "cocok" => {
            butuh(args, 2, "cocok")?;
            let teks = butuh_teks(&args[0], "cocok")?;
            let pola = butuh_teks(&args[1], "cocok")?;
            Nilai::Logika(cocok_pola(teks, pola))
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

/// Cocokkan teks dengan pola glob sederhana: `*` (nol atau lebih karakter)
/// dan `?` (tepat satu karakter). Pencocokan bersifat case-sensitive.
fn cocok_pola(teks: &str, pola: &str) -> bool {
    let teks: Vec<char> = teks.chars().collect();
    let pola: Vec<char> = pola.chars().collect();
    let (mut i, mut j) = (0, 0);
    let mut bintang: Option<usize> = None;
    let mut simpan = 0;

    while i < teks.len() {
        if j < pola.len() && (pola[j] == '?' || pola[j] == teks[i]) {
            i += 1;
            j += 1;
        } else if j < pola.len() && pola[j] == '*' {
            bintang = Some(j);
            simpan = i;
            j += 1;
        } else if let Some(posisi) = bintang {
            j = posisi + 1;
            simpan += 1;
            i = simpan;
        } else {
            return false;
        }
    }

    while j < pola.len() && pola[j] == '*' {
        j += 1;
    }

    j == pola.len()
}

fn format_teks(template: &str, nilai: &[Nilai]) -> Result<String, String> {
    let karakter: Vec<char> = template.chars().collect();
    let mut hasil = String::with_capacity(template.len());
    let mut posisi = 0;
    let mut posisi_otomatis = 0;

    while posisi < karakter.len() {
        let c = karakter[posisi];

        if c == '{' {
            if karakter.get(posisi + 1) == Some(&'{') {
                hasil.push('{');
                posisi += 2;
                continue;
            }

            let akhir = karakter[posisi + 1..]
                .iter()
                .position(|&k| k == '}')
                .map(|offset| posisi + 1 + offset)
                .ok_or_else(|| "Galat Format: placeholder '{' tidak ditutup".to_string())?;
            let isi: String = karakter[posisi + 1..akhir].iter().collect();
            let isi = isi.trim();
            let (nama, spesifikasi) = match isi.split_once(':') {
                Some((nama, spesifikasi)) => (nama.trim(), spesifikasi),
                None => (isi, ""),
            };
            let pengganti = placeholder(nama, nilai, &mut posisi_otomatis)?;
            hasil.push_str(&format_nilai(&pengganti, spesifikasi)?);
            posisi = akhir + 1;
            continue;
        }

        if c == '}' {
            if karakter.get(posisi + 1) == Some(&'}') {
                hasil.push('}');
                posisi += 2;
                continue;
            }
            return Err("Galat Format: '}' tanpa pasangan".to_string());
        }

        hasil.push(c);
        posisi += 1;
    }

    Ok(hasil)
}

fn format_nilai(nilai: &Nilai, spesifikasi: &str) -> Result<String, String> {
    if spesifikasi.is_empty() {
        return Ok(nilai.to_string());
    }

    let karakter: Vec<char> = spesifikasi.chars().collect();
    let mut posisi = 0;
    let mut pengisi = ' ';
    let mut rata = None;

    if let Some(&awal) = karakter.first()
        && matches!(awal, '<' | '>' | '^')
    {
        rata = Some(awal);
        posisi = 1;
    } else if karakter.len() >= 2 && matches!(karakter[1], '<' | '>' | '^') {
        pengisi = karakter[0];
        rata = Some(karakter[1]);
        posisi = 2;
    }

    let sisa: String = karakter[posisi..].iter().collect();
    if sisa.is_empty() {
        return Err(format!(
            "Galat Format: spesifikasi '{}' tidak lengkap",
            spesifikasi
        ));
    }

    let (lebar_teks, presisi_teks) = match sisa.split_once('.') {
        Some((lebar, presisi)) => (lebar, Some(presisi)),
        None => (sisa.as_str(), None),
    };

    let lebar = if lebar_teks.is_empty() {
        None
    } else {
        Some(
            lebar_teks
                .parse::<usize>()
                .map_err(|_| format!("Galat Format: lebar '{}' bukan angka valid", lebar_teks))?,
        )
    };

    let presisi = match presisi_teks {
        Some(teks) => Some(
            teks.parse::<usize>()
                .map_err(|_| format!("Galat Format: presisi '{}' bukan angka valid", teks))?,
        ),
        None => None,
    };

    if presisi.is_some() && !matches!(nilai, Nilai::Angka(_)) {
        return Err("Galat Format: presisi hanya berlaku untuk angka".to_string());
    }

    let mut teks = match (nilai, presisi) {
        (Nilai::Angka(angka), Some(presisi)) => format!("{:.*}", presisi, angka),
        _ => nilai.to_string(),
    };

    if let Some(lebar) = lebar {
        let panjang = teks.chars().count();
        if panjang < lebar {
            let total = lebar - panjang;
            let rata = rata.unwrap_or(if matches!(nilai, Nilai::Angka(_)) {
                '>'
            } else {
                '<'
            });
            let (kiri, kanan) = match rata {
                '>' => (total, 0),
                '^' => (total / 2, total - total / 2),
                _ => (0, total),
            };
            teks = format!(
                "{}{}{}",
                std::iter::repeat_n(pengisi, kiri).collect::<String>(),
                teks,
                std::iter::repeat_n(pengisi, kanan).collect::<String>()
            );
        }
    }

    Ok(teks)
}

fn placeholder(nama: &str, nilai: &[Nilai], posisi_otomatis: &mut usize) -> Result<Nilai, String> {
    if nama.is_empty() {
        let hasil = nilai.get(*posisi_otomatis).cloned().ok_or_else(|| {
            format!(
                "Galat Format: placeholder ke-{} tidak punya nilai",
                *posisi_otomatis + 1
            )
        })?;
        *posisi_otomatis += 1;
        return Ok(hasil);
    }

    if let Ok(indeks) = nama.parse::<usize>() {
        return nilai
            .get(indeks)
            .cloned()
            .ok_or_else(|| format!("Galat Format: placeholder '{{{}}}' tidak punya nilai", nama));
    }

    for item in nilai {
        if let Nilai::Kamus(kamus) = item
            && let Some(hasil) = kamus.borrow().get(nama).cloned()
        {
            return Ok(hasil);
        }
    }

    Err(format!(
        "Galat Format: placeholder '{{{}}}' tidak ditemukan pada nilai",
        nama
    ))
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
