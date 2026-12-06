//! Pengodean dan penguraian JSON sederhana tanpa dependensi eksternal.
//!
//! Nilai Svara dipetakan langsung ke JSON: `kamus` menjadi object, `daftar`
//! menjadi array, `kosong` menjadi `null`, dan fungsi ditolak karena tidak
//! punya representasi JSON.

use super::util::{butuh, butuh_teks};
use crate::runtime::nilai::Nilai;
use std::collections::HashMap;

pub(super) fn panggil(nama: &str, args: &[Nilai]) -> Result<Option<Nilai>, String> {
    let hasil = match nama {
        "json_urai" => {
            butuh(args, 1, "json_urai")?;
            let teks = butuh_teks(&args[0], "json_urai")?;
            urai(teks)?
        }
        "json_tulis" => {
            butuh(args, 1, "json_tulis")?;
            Nilai::teks(tulis(&args[0], false)?)
        }
        "json_tulis_indah" => {
            butuh(args, 1, "json_tulis_indah")?;
            Nilai::teks(tulis(&args[0], true)?)
        }
        _ => return Ok(None),
    };

    Ok(Some(hasil))
}

fn urai(teks: &str) -> Result<Nilai, String> {
    let mut pengurai = Pengurai::baru(teks);
    pengurai.urai()
}

fn tulis(nilai: &Nilai, indah: bool) -> Result<String, String> {
    tulis_dalam(nilai, indah, 0, 0)
}

fn tulis_dalam(
    nilai: &Nilai,
    indah: bool,
    level: usize,
    kedalaman: usize,
) -> Result<String, String> {
    if kedalaman > 64 {
        return Err("Galat JSON: struktur terlalu dalam atau bersiklus".to_string());
    }

    let hasil = match nilai {
        Nilai::Angka(angka) => {
            if !angka.is_finite() {
                return Err("Galat JSON: angka tidak hingga tidak bisa ditulis".to_string());
            }
            angka.to_string()
        }
        Nilai::Teks(teks) => tulis_teks(teks),
        Nilai::Logika(nilai) => nilai.to_string(),
        Nilai::Kosong => "null".to_string(),
        Nilai::Daftar(daftar) => {
            let isi = daftar.borrow();
            if isi.is_empty() {
                "[]".to_string()
            } else {
                let bagian: Result<Vec<String>, String> = isi
                    .iter()
                    .map(|item| tulis_dalam(item, indah, level + 1, kedalaman + 1))
                    .collect();
                let bagian = bagian?;
                if indah {
                    let indentasi = "  ".repeat(level + 1);
                    let penutup = "  ".repeat(level);
                    format!(
                        "[\n{}{}\n{}]",
                        indentasi,
                        bagian.join(&format!(",\n{}", indentasi)),
                        penutup
                    )
                } else {
                    format!("[{}]", bagian.join(","))
                }
            }
        }
        Nilai::Kamus(kamus) => {
            let isi = kamus.borrow();
            if isi.is_empty() {
                "{}".to_string()
            } else {
                let mut kunci: Vec<&String> = isi.keys().collect();
                kunci.sort();
                let bagian: Result<Vec<String>, String> = kunci
                    .into_iter()
                    .map(|kunci| {
                        let nilai = tulis_dalam(&isi[kunci], indah, level + 1, kedalaman + 1)?;
                        Ok(format!(
                            "{}{}{}",
                            tulis_teks(kunci),
                            if indah { ": " } else { ":" },
                            nilai
                        ))
                    })
                    .collect();
                let bagian = bagian?;
                if indah {
                    let indentasi = "  ".repeat(level + 1);
                    let penutup = "  ".repeat(level);
                    format!(
                        "{{\n{}{}\n{}}}",
                        indentasi,
                        bagian.join(&format!(",\n{}", indentasi)),
                        penutup
                    )
                } else {
                    format!("{{{}}}", bagian.join(","))
                }
            }
        }
        Nilai::Fungsi(_) => {
            return Err("Galat JSON: fungsi tidak bisa ditulis sebagai JSON".to_string());
        }
    };

    Ok(hasil)
}

fn tulis_teks(teks: &str) -> String {
    let mut hasil = String::with_capacity(teks.len() + 2);
    hasil.push('"');
    for karakter in teks.chars() {
        match karakter {
            '"' => hasil.push_str("\\\""),
            '\\' => hasil.push_str("\\\\"),
            '\n' => hasil.push_str("\\n"),
            '\r' => hasil.push_str("\\r"),
            '\t' => hasil.push_str("\\t"),
            '\u{08}' => hasil.push_str("\\b"),
            '\u{0C}' => hasil.push_str("\\f"),
            c if (c as u32) < 0x20 => hasil.push_str(&format!("\\u{:04x}", c as u32)),
            c => hasil.push(c),
        }
    }
    hasil.push('"');
    hasil
}

struct Pengurai {
    karakter: Vec<char>,
    posisi: usize,
}

impl Pengurai {
    fn baru(teks: &str) -> Self {
        Self {
            karakter: teks.chars().collect(),
            posisi: 0,
        }
    }

    fn intip(&self) -> Option<char> {
        self.karakter.get(self.posisi).copied()
    }

    fn maju(&mut self) -> Option<char> {
        let karakter = self.intip();
        self.posisi += 1;
        karakter
    }

    fn lewati_spasi(&mut self) {
        while self.intip().is_some_and(char::is_whitespace) {
            self.maju();
        }
    }

    fn galat(&self, pesan: impl AsRef<str>) -> String {
        format!(
            "Galat JSON: {} pada posisi {}",
            pesan.as_ref(),
            self.posisi + 1
        )
    }

    fn urai(&mut self) -> Result<Nilai, String> {
        self.lewati_spasi();
        let nilai = self.urai_nilai()?;
        self.lewati_spasi();
        if self.posisi != self.karakter.len() {
            return Err(self.galat("masih ada teks setelah nilai JSON"));
        }
        Ok(nilai)
    }

    fn urai_nilai(&mut self) -> Result<Nilai, String> {
        match self.intip() {
            Some('{') => self.urai_objek(),
            Some('[') => self.urai_larik(),
            Some('"') => Ok(Nilai::teks(self.urai_teks()?)),
            Some('t') => {
                self.harapkan_literal("true")?;
                Ok(Nilai::Logika(true))
            }
            Some('f') => {
                self.harapkan_literal("false")?;
                Ok(Nilai::Logika(false))
            }
            Some('n') => {
                self.harapkan_literal("null")?;
                Ok(Nilai::Kosong)
            }
            Some(c) if c == '-' || c.is_ascii_digit() => self.urai_angka(),
            Some(c) => Err(self.galat(format!("karakter '{}' tidak valid", c))),
            None => Err(self.galat("nilai JSON tidak ditemukan")),
        }
    }

    fn harapkan_literal(&mut self, literal: &str) -> Result<(), String> {
        for target in literal.chars() {
            if self.maju() != Some(target) {
                return Err(self.galat(format!("diharapkan literal '{}'", literal)));
            }
        }
        Ok(())
    }

    fn urai_objek(&mut self) -> Result<Nilai, String> {
        self.maju(); // {
        self.lewati_spasi();
        let mut isi = HashMap::new();

        if self.intip() == Some('}') {
            self.maju();
            return Ok(Nilai::kamus(isi));
        }

        loop {
            self.lewati_spasi();
            if self.intip() != Some('"') {
                return Err(self.galat("kunci object harus berupa teks"));
            }
            let kunci = self.urai_teks()?;
            self.lewati_spasi();
            if self.maju() != Some(':') {
                return Err(self.galat("diharapkan ':' setelah kunci object"));
            }
            self.lewati_spasi();
            let nilai = self.urai_nilai()?;
            isi.insert(kunci, nilai);
            self.lewati_spasi();

            match self.maju() {
                Some(',') => continue,
                Some('}') => break,
                _ => return Err(self.galat("diharapkan ',' atau '}' di dalam object")),
            }
        }

        Ok(Nilai::kamus(isi))
    }

    fn urai_larik(&mut self) -> Result<Nilai, String> {
        self.maju(); // [
        self.lewati_spasi();
        let mut isi = Vec::new();

        if self.intip() == Some(']') {
            self.maju();
            return Ok(Nilai::daftar(isi));
        }

        loop {
            self.lewati_spasi();
            isi.push(self.urai_nilai()?);
            self.lewati_spasi();

            match self.maju() {
                Some(',') => continue,
                Some(']') => break,
                _ => return Err(self.galat("diharapkan ',' atau ']' di dalam array")),
            }
        }

        Ok(Nilai::daftar(isi))
    }

    fn urai_teks(&mut self) -> Result<String, String> {
        self.maju(); // "
        let mut hasil = String::new();

        loop {
            match self.maju() {
                Some('"') => break,
                Some('\\') => match self.maju() {
                    Some('"') => hasil.push('"'),
                    Some('\\') => hasil.push('\\'),
                    Some('/') => hasil.push('/'),
                    Some('b') => hasil.push('\u{08}'),
                    Some('f') => hasil.push('\u{0C}'),
                    Some('n') => hasil.push('\n'),
                    Some('r') => hasil.push('\r'),
                    Some('t') => hasil.push('\t'),
                    Some('u') => {
                        let tinggi = self.urai_hex4()?;
                        let kode = if (0xD800..=0xDBFF).contains(&tinggi) {
                            if self.maju() != Some('\\') || self.maju() != Some('u') {
                                return Err(self.galat("pasangan surrogate tidak lengkap"));
                            }
                            let rendah = self.urai_hex4()?;
                            if !(0xDC00..=0xDFFF).contains(&rendah) {
                                return Err(self.galat("surrogate rendah tidak valid"));
                            }
                            0x10000 + ((tinggi - 0xD800) << 10) + (rendah - 0xDC00)
                        } else {
                            tinggi
                        };
                        let karakter = char::from_u32(kode)
                            .ok_or_else(|| self.galat("escape unicode tidak valid"))?;
                        hasil.push(karakter);
                    }
                    Some(lain) => {
                        return Err(self.galat(format!("escape '\\{}' tidak dikenal", lain)));
                    }
                    None => return Err(self.galat("teks tidak ditutup")),
                },
                Some(karakter) => hasil.push(karakter),
                None => return Err(self.galat("teks tidak ditutup")),
            }
        }

        Ok(hasil)
    }

    fn urai_hex4(&mut self) -> Result<u32, String> {
        let mut nilai = 0u32;
        for _ in 0..4 {
            let karakter = self
                .maju()
                .ok_or_else(|| self.galat("escape unicode tidak lengkap"))?;
            let digit = karakter
                .to_digit(16)
                .ok_or_else(|| self.galat("escape unicode tidak valid"))?;
            nilai = nilai * 16 + digit;
        }
        Ok(nilai)
    }

    fn urai_angka(&mut self) -> Result<Nilai, String> {
        let mulai = self.posisi;

        if self.intip() == Some('-') {
            self.maju();
        }

        let awal_digit = self.posisi;
        while self.intip().is_some_and(|c| c.is_ascii_digit()) {
            self.maju();
        }
        if self.posisi == awal_digit {
            return Err(self.galat("angka tidak valid"));
        }

        if self.intip() == Some('.') {
            self.maju();
            let awal_pecahan = self.posisi;
            while self.intip().is_some_and(|c| c.is_ascii_digit()) {
                self.maju();
            }
            if self.posisi == awal_pecahan {
                return Err(self.galat("pecahan angka tidak valid"));
            }
        }

        if matches!(self.intip(), Some('e') | Some('E')) {
            self.maju();
            if matches!(self.intip(), Some('+') | Some('-')) {
                self.maju();
            }
            let awal_eksponen = self.posisi;
            while self.intip().is_some_and(|c| c.is_ascii_digit()) {
                self.maju();
            }
            if self.posisi == awal_eksponen {
                return Err(self.galat("eksponen angka tidak valid"));
            }
        }

        let teks: String = self.karakter[mulai..self.posisi].iter().collect();
        let angka = teks
            .parse::<f64>()
            .map_err(|_| self.galat(format!("angka '{}' tidak valid", teks)))?;
        Ok(Nilai::Angka(angka))
    }
}
