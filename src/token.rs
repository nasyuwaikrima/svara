#[derive(Debug, Clone, PartialEq)]
pub enum JenisToken {
    // Kata Kunci (Keywords)
    Impor,      // impor
    Tetap,      // tetap
    Variabel,   // variabel
    Fungsi,     // fungsi
    Jika,       // jika
    Selainnya,  // selainnya
    Ulang,      // ulang
    Kembali,    // kembali
    Benar,      // benar
    Salah,      // salah

    // Literal & Identitas
    Identitas(String),
    Teks(String),
    Angka(f64),

    // Operator Matematika & Logika
    SamaDengan,
    SamaSama,
    TidakSama,
    Tambah,
    Kurang,
    Kali,
    Bagi,
    LebihBesar,
    LebihKecil,

    // Tanda Baca
    KurungBuka,
    KurungTutup,
    KurawalBuka,
    KurawalTutup,
    Koma,
    TitikDua,

    AkhirBaris,
    AkhirFile,
}

#[derive(Debug, Clone)]
pub struct Token {
    pub jenis: JenisToken,
    pub baris: usize,
    pub kolom: usize,
}
