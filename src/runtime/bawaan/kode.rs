//! Bantuan pengodean teks: Base64 dan heksadesimal.

use super::util::{butuh, butuh_teks};
use crate::runtime::nilai::Nilai;

const TABEL_BASE64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

pub(super) fn panggil(nama: &str, args: &[Nilai]) -> Result<Option<Nilai>, String> {
    let hasil = match nama {
        "base64_encode" => {
            butuh(args, 1, "base64_encode")?;
            let teks = butuh_teks(&args[0], "base64_encode")?;
            Nilai::teks(base64_encode(teks.as_bytes()))
        }
        "base64_decode" => {
            butuh(args, 1, "base64_decode")?;
            let teks = butuh_teks(&args[0], "base64_decode")?;
            let bytes = base64_decode(teks)?;
            let hasil = String::from_utf8(bytes)
                .map_err(|_| "Galat Kode: hasil Base64 bukan teks UTF-8 yang valid".to_string())?;
            Nilai::teks(hasil)
        }
        "hex_encode" => {
            butuh(args, 1, "hex_encode")?;
            let teks = butuh_teks(&args[0], "hex_encode")?;
            Nilai::teks(hex_encode(teks.as_bytes()))
        }
        "hex_decode" => {
            butuh(args, 1, "hex_decode")?;
            let teks = butuh_teks(&args[0], "hex_decode")?;
            let bytes = hex_decode(teks)?;
            let hasil = String::from_utf8(bytes)
                .map_err(|_| "Galat Kode: hasil hex bukan teks UTF-8 yang valid".to_string())?;
            Nilai::teks(hasil)
        }
        "url_encode" => {
            butuh(args, 1, "url_encode")?;
            let teks = butuh_teks(&args[0], "url_encode")?;
            Nilai::teks(url_encode(teks))
        }
        "url_decode" => {
            butuh(args, 1, "url_decode")?;
            let teks = butuh_teks(&args[0], "url_decode")?;
            let bytes = url_decode(teks)?;
            let hasil = String::from_utf8(bytes)
                .map_err(|_| "Galat Kode: hasil URL bukan teks UTF-8 yang valid".to_string())?;
            Nilai::teks(hasil)
        }
        _ => return Ok(None),
    };

    Ok(Some(hasil))
}

fn base64_encode(bytes: &[u8]) -> String {
    let mut hasil = String::with_capacity(bytes.len().div_ceil(3) * 4);

    for bagian in bytes.chunks(3) {
        let b0 = bagian[0];
        let b1 = bagian.get(1).copied();
        let b2 = bagian.get(2).copied();

        hasil.push(TABEL_BASE64[(b0 >> 2) as usize] as char);
        hasil.push(TABEL_BASE64[(((b0 & 0b11) << 4) | (b1.unwrap_or(0) >> 4)) as usize] as char);

        match b1 {
            Some(b1) => {
                hasil.push(
                    TABEL_BASE64[(((b1 & 0b1111) << 2) | (b2.unwrap_or(0) >> 6)) as usize] as char,
                );
            }
            None => hasil.push('='),
        }

        match b2 {
            Some(b2) => hasil.push(TABEL_BASE64[(b2 & 0b11_1111) as usize] as char),
            None => hasil.push('='),
        }
    }

    hasil
}

fn base64_decode(teks: &str) -> Result<Vec<u8>, String> {
    let mut hasil = Vec::new();
    let mut buffer = 0u32;
    let mut bit = 0u32;

    for karakter in teks.chars() {
        if karakter.is_whitespace() {
            continue;
        }
        if karakter == '=' {
            break;
        }
        let nilai = nilai_base64(karakter).ok_or_else(|| {
            format!(
                "Galat Kode: karakter '{}' bukan bagian Base64 yang valid",
                karakter
            )
        })?;
        buffer = (buffer << 6) | nilai as u32;
        bit += 6;

        if bit >= 8 {
            bit -= 8;
            hasil.push((buffer >> bit) as u8);
            buffer &= (1 << bit) - 1;
        }
    }

    Ok(hasil)
}

fn nilai_base64(karakter: char) -> Option<u8> {
    match karakter {
        'A'..='Z' => Some(karakter as u8 - b'A'),
        'a'..='z' => Some(karakter as u8 - b'a' + 26),
        '0'..='9' => Some(karakter as u8 - b'0' + 52),
        '+' => Some(62),
        '/' => Some(63),
        _ => None,
    }
}

fn hex_encode(bytes: &[u8]) -> String {
    let mut hasil = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        hasil.push_str(&format!("{:02x}", byte));
    }
    hasil
}

fn url_encode(teks: &str) -> String {
    let mut hasil = String::with_capacity(teks.len());
    for byte in teks.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                hasil.push(byte as char);
            }
            _ => hasil.push_str(&format!("%{:02X}", byte)),
        }
    }
    hasil
}

fn url_decode(teks: &str) -> Result<Vec<u8>, String> {
    let bytes = teks.as_bytes();
    let mut hasil = Vec::with_capacity(bytes.len());
    let mut i = 0;

    while i < bytes.len() {
        match bytes[i] {
            b'%' => {
                if i + 2 >= bytes.len() {
                    return Err("Galat Kode: escape URL '%' tidak lengkap".to_string());
                }
                let tinggi = (bytes[i + 1] as char).to_digit(16).ok_or_else(|| {
                    format!(
                        "Galat Kode: escape URL '%{}{}' tidak valid",
                        bytes[i + 1] as char,
                        bytes[i + 2] as char
                    )
                })?;
                let rendah = (bytes[i + 2] as char).to_digit(16).ok_or_else(|| {
                    format!(
                        "Galat Kode: escape URL '%{}{}' tidak valid",
                        bytes[i + 1] as char,
                        bytes[i + 2] as char
                    )
                })?;
                hasil.push(((tinggi << 4) | rendah) as u8);
                i += 3;
            }
            b'+' => {
                hasil.push(b' ');
                i += 1;
            }
            byte => {
                hasil.push(byte);
                i += 1;
            }
        }
    }

    Ok(hasil)
}

fn hex_decode(teks: &str) -> Result<Vec<u8>, String> {
    let karakter: Vec<char> = teks.chars().filter(|c| !c.is_whitespace()).collect();
    if !karakter.len().is_multiple_of(2) {
        return Err("Galat Kode: jumlah digit hex harus genap".to_string());
    }

    let mut hasil = Vec::with_capacity(karakter.len() / 2);
    for pasangan in karakter.chunks(2) {
        let tinggi = pasangan[0]
            .to_digit(16)
            .ok_or_else(|| format!("Galat Kode: digit hex '{}' tidak valid", pasangan[0]))?;
        let rendah = pasangan[1]
            .to_digit(16)
            .ok_or_else(|| format!("Galat Kode: digit hex '{}' tidak valid", pasangan[1]))?;
        hasil.push(((tinggi << 4) | rendah) as u8);
    }

    Ok(hasil)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_bolak_balik() {
        for teks in ["", "S", "Sv", "Svara", "halo dunia!", "ñ☃"] {
            assert_eq!(
                base64_decode(&base64_encode(teks.as_bytes())).unwrap(),
                teks.as_bytes()
            );
        }
        assert_eq!(base64_encode(b"Svara"), "U3ZhcmE=");
    }

    #[test]
    fn hex_bolak_balik() {
        assert_eq!(hex_encode(b"Svara"), "5376617261");
        assert_eq!(hex_decode("5376617261").unwrap(), b"Svara");
        assert!(hex_decode("abc").is_err());
    }

    #[test]
    fn url_bolak_balik() {
        assert_eq!(url_encode("halo dunia!"), "halo%20dunia%21");
        assert_eq!(url_encode("a+b&c=d"), "a%2Bb%26c%3Dd");
        assert_eq!(url_decode("halo+dunia%21").unwrap(), b"halo dunia!");
        assert_eq!(url_encode("ñ☃"), "%C3%B1%E2%98%83");
        assert!(url_decode("%2").is_err());
        assert!(url_decode("%zz").is_err());
    }
}
