#[derive(Debug, Clone, PartialEq)]
pub enum JenisToken {
    // Kata Kunci (Keywords)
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
    Identitas(String), // nama variabel atau fungsi
    Teks(String),      // "halo dunia"
    Angka(f64),        // 10, 3.14

    // Operator Matematika & Logika
    SamaDengan,        // =
    SamaSama,          // ==
    TidakSama,         // !=
    Tambah,            // +
    Kurang,            // -
    Kali,              // *
    Bagi,              // /
    LebihBesar,        // >
    LebihKecil,        // <

    // Tanda Baca (Delimiters)
    KurungBuka,        // (
    KurungTutup,       // )
    KurawalBuka,       // {
    KurawalTutup,      // }
    Koma,              // ,
    TitikDua,          // :

    AkhirBaris,        // \n
    AkhirFile,         // EOF
}

#[derive(Debug, Clone)]
pub struct Token {
    pub jenis: JenisToken,
    pub baris: usize,
}
