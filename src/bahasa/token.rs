#[derive(Debug, Clone, PartialEq)]
pub enum JenisToken {
    // Kata Kunci (Keywords)
    Impor,     // impor
    Tetap,     // tetap
    Variabel,  // variabel
    Fungsi,    // fungsi
    Jika,      // jika
    Selainnya, // selainnya
    Pilih,     // pilih
    Kasus,     // kasus
    Ulang,     // ulang
    Untuk,     // untuk
    Dalam,     // dalam
    Kembali,   // kembali
    Hentikan,  // hentikan
    Lanjut,    // lanjut
    Coba,      // coba
    Tangkap,   // tangkap
    Akhirnya,  // akhirnya
    Lempar,    // lempar
    Uji,       // uji
    Benar,     // benar
    Salah,     // salah
    Kosong,    // kosong
    Dan,       // dan / &&
    Atau,      // atau / ||
    Tidak,     // tidak / !
    Struktur,  // struct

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
    Modulo,
    Pangkat,
    LebihBesar,
    LebihKecil,
    LebihBesarSama,
    LebihKecilSama,
    TambahSama,
    KurangSama,
    KaliSama,
    BagiSama,
    ModuloSama,
    PangkatSama,
    Ampersand,  // &
    Pipa,       // |
    Karet,      // ^
    Tilde,      // ~
    GeserKiri,  // <<
    GeserKanan, // >>
    Panah,      // ->

    // Tanda Baca
    KurungBuka,
    KurungTutup,
    KurungSikuBuka,
    KurungSikuTutup,
    KurawalBuka,
    KurawalTutup,
    Koma,
    Titik,
    TitikDua,
    TitikKoma,
    Tanya,
    GabungKosong, // ??

    AkhirBaris,
    AkhirFile,
}

#[derive(Debug, Clone)]
pub struct Token {
    pub jenis: JenisToken,
    pub baris: usize,
    pub kolom: usize,
}
