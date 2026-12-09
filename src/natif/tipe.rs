//! Tipe statis yang dikenal backend natif.
//!
//! Sejak F2, backend mendukung subset Svara Core: bilangan `i64`, byte `u8`,
//! `bool`, pointer `*T`, array panjang tetap `[N]T`, dan `struct`.
//!
//! Representasi nilai di register selalu 64 bit. Nilai agregat (struct dan
//! array) direpresentasikan sebagai **pointer ke memori** yang dialokasikan di
//! arena. Dengan begitu, satu variabel agregat tetap menempati satu slot 8 byte
//! dan dapat disalin seperti pointer. Field `u8`/`bool` di dalam struct tetap
//! disimpan selebar 1 byte tanpa padding implisit, sesuai spesifikasi Core v0.

use super::super::bahasa::ast::AnotasiTipe;
use crate::diagnostik::Galat;
use std::collections::HashMap;

/// Tipe statis backend natif.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Tipe {
    /// Bilangan bulat bertanda 64 bit.
    Bilangan,
    /// Byte tanpa tanda 8 bit.
    U8,
    /// Logika 0/1.
    Logika,
    /// Teks dinamis: pointer ke blok `[panjang][byte...]`.
    Teks,
    /// Daftar bilangan dinamis (kompatibilitas M1).
    Daftar,
    /// Daftar teks dinamis (kompatibilitas M1).
    DaftarTeks,
    /// Pointer mentah `*T`.
    Penunjuk(Box<Tipe>),
    /// Array panjang tetap `[N]T`; nilainya pointer ke elemen pertama.
    Array(usize, Box<Tipe>),
    /// Struct bernama; nilainya pointer ke blok field.
    Struktur(String),
    /// Tidak ada nilai.
    Kosong,
}

impl Tipe {
    pub(super) fn nama(&self) -> String {
        match self {
            Tipe::Bilangan => "bilangan".to_string(),
            Tipe::U8 => "u8".to_string(),
            Tipe::Logika => "logika".to_string(),
            Tipe::Teks => "teks".to_string(),
            Tipe::Daftar => "daftar".to_string(),
            Tipe::DaftarTeks => "daftar teks".to_string(),
            Tipe::Penunjuk(dalam) => format!("*{}", dalam.nama()),
            Tipe::Array(panjang, elemen) => format!("[{}]{}", panjang, elemen.nama()),
            Tipe::Struktur(nama) => nama.clone(),
            Tipe::Kosong => "kosong".to_string(),
        }
    }

    /// Ukuran satu nilai bila disimpan berurutan di memori.
    ///
    /// Semua nilai agregat direpresentasikan sebagai pointer 8 byte. Hanya
    /// `u8` dan `bool` yang benar-benar selebar 1 byte.
    pub(super) fn ukuran_nilai(&self) -> usize {
        match self {
            Tipe::U8 | Tipe::Logika => 1,
            Tipe::Kosong => 0,
            _ => 8,
        }
    }

    /// Ukuran satu elemen array dengan tipe elemen `self`.
    pub(super) fn ukuran_elemen(&self) -> usize {
        self.ukuran_nilai()
    }

    /// Apakah nilai bertipe `self` dapat dipakai di tempat yang mengharapkan
    /// `target`. Konversi implisit hanya diizinkan antara `u8` dan bilangan
    /// bulat; pointer tidak pernah dikonversi implisit.
    pub(super) fn kompatibel_dengan(&self, target: &Tipe) -> bool {
        if self == target {
            return true;
        }
        // Pointer ke `u8` berperan seperti `void*`: arena mengembalikan `*u8`
        // dan pemanggil dapat menafsirkannya sebagai pointer bertipe. Semua
        // pointer tetap berupa alamat 64-bit, jadi konversi ini tanpa biaya.
        if let (Tipe::Penunjuk(kiri), Tipe::Penunjuk(kanan)) = (self, target) {
            if matches!(kiri.as_ref(), Tipe::U8) || matches!(kanan.as_ref(), Tipe::U8) {
                return true;
            }
        }
        matches!(
            (self, target),
            (Tipe::U8, Tipe::Bilangan) | (Tipe::Bilangan, Tipe::U8)
        )
    }
}

/// Kumpulan deklarasi struct: nama -> field beserta anotasinya.
pub(super) type PetaStruktur = HashMap<String, Vec<(String, AnotasiTipe)>>;

/// Resolusi anotasi tipe permukaan menjadi tipe backend.
pub(super) fn resolusi(anotasi: &AnotasiTipe, struktur: &PetaStruktur) -> Result<Tipe, Galat> {
    match anotasi {
        AnotasiTipe::Nama(nama) => match nama.as_str() {
            "i64" | "bilangan" | "int" => Ok(Tipe::Bilangan),
            "u8" | "byte" => Ok(Tipe::U8),
            "bool" | "logika" => Ok(Tipe::Logika),
            "teks" | "string" => Ok(Tipe::Teks),
            "kosong" | "void" => Ok(Tipe::Kosong),
            lain => {
                if struktur.contains_key(lain) {
                    Ok(Tipe::Struktur(lain.to_string()))
                } else {
                    Err(Galat::kompilasi(format!(
                        "tipe '{}' tidak dikenal; deklarasikan 'struct {}' lebih dahulu",
                        lain, lain
                    )))
                }
            }
        },
        AnotasiTipe::Penunjuk(dalam) => Ok(Tipe::Penunjuk(Box::new(resolusi(dalam, struktur)?))),
        AnotasiTipe::Array(panjang, elemen) => Ok(Tipe::Array(
            *panjang,
            Box::new(resolusi(elemen, struktur)?),
        )),
    }
}

/// Hitung offset field struct tanpa padding implisit.
pub(super) fn tata_letak(
    nama: &str,
    struktur: &PetaStruktur,
    sedang: &mut Vec<String>,
) -> Result<Vec<(String, Tipe, usize)>, Galat> {
    if sedang.iter().any(|item| item == nama) {
        return Err(Galat::kompilasi(format!(
            "struct '{}' memuat dirinya sendiri tanpa pointer; gunakan '*{}'",
            nama, nama
        )));
    }
    let bidang = struktur.get(nama).ok_or_else(|| {
        Galat::kompilasi(format!("struct '{}' belum dideklarasikan", nama))
    })?;

    sedang.push(nama.to_string());
    let mut hasil = Vec::with_capacity(bidang.len());
    let mut offset = 0usize;
    for (nama_bidang, anotasi) in bidang {
        let tipe = resolusi(anotasi, struktur)?;
        // Nilai agregat (struct/array) direpresentasikan sebagai pointer,
        // sehingga field-nya menempati 8 byte. Array tetap dialokasikan
        // terpisah saat dibuat.
        let ukuran = tipe.ukuran_nilai();
        hasil.push((nama_bidang.clone(), tipe, offset));
        offset += ukuran;
    }
    sedang.pop();
    Ok(hasil)
}

/// Ukuran total struct (tanpa padding implisit).
pub(super) fn ukuran_struktur(
    nama: &str,
    struktur: &PetaStruktur,
    sedang: &mut Vec<String>,
) -> Result<usize, Galat> {
    let tata = tata_letak(nama, struktur, sedang)?;
    Ok(tata
        .last()
        .map(|(_, tipe, offset)| offset + tipe.ukuran_nilai())
        .unwrap_or(0))
}
