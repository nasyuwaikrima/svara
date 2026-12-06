use crate::runtime::nilai::Nilai;

pub(super) fn butuh(args: &[Nilai], jumlah: usize, nama: &str) -> Result<(), String> {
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

pub(super) fn butuh_teks<'a>(nilai: &'a Nilai, nama: &str) -> Result<&'a str, String> {
    match nilai {
        Nilai::Teks(teks) => Ok(teks),
        lain => Err(format!(
            "Galat Tipe: '{}' membutuhkan teks, bukan '{}'",
            nama,
            lain.tipe()
        )),
    }
}

pub(super) fn butuh_angka(nilai: &Nilai, nama: &str) -> Result<f64, String> {
    match nilai {
        Nilai::Angka(angka) => Ok(*angka),
        lain => Err(format!(
            "Galat Tipe: '{}' membutuhkan angka, bukan '{}'",
            nama,
            lain.tipe()
        )),
    }
}

/// Ambil angka bulat (tanpa pecahan) sebagai `i64`.
pub(super) fn butuh_bulat(nilai: &Nilai, nama: &str) -> Result<i64, String> {
    let angka = butuh_angka(nilai, nama)?;
    if !angka.is_finite() || angka.fract() != 0.0 {
        return Err(format!(
            "Galat Argumen: '{}' membutuhkan bilangan bulat",
            nama
        ));
    }
    Ok(angka as i64)
}

pub(super) fn butuh_daftar(nilai: &Nilai, nama: &str) -> Result<Vec<Nilai>, String> {
    match nilai {
        Nilai::Daftar(daftar) => Ok(daftar.borrow().clone()),
        lain => Err(format!(
            "Galat Tipe: '{}' membutuhkan daftar, bukan '{}'",
            nama,
            lain.tipe()
        )),
    }
}

pub(super) fn butuh_daftar_angka(nilai: &Nilai, nama: &str) -> Result<Vec<f64>, String> {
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

pub(super) fn rentang_potong(
    args: &[Nilai],
    panjang: usize,
    nama: &str,
) -> Result<(usize, usize), String> {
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

pub(super) fn posisi_arg(nilai: &Nilai, panjang: usize, nama: &str) -> Result<usize, String> {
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
