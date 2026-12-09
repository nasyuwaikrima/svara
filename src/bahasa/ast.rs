/// Anotasi tipe yang ditulis di permukaan bahasa (Svara Core).
///
/// Anotasi masih belum diresolusi menjadi tipe statis backend; resolusi
/// dilakukan oleh `natif::tipe` setelah semua `struct` diketahui.
#[derive(Debug, Clone, PartialEq)]
pub enum AnotasiTipe {
    Nama(String),
    Penunjuk(Box<AnotasiTipe>),
    Array(usize, Box<AnotasiTipe>),
}

#[derive(Debug, Clone)]
pub enum Ekspresi {
    Angka(f64),
    Teks(String),
    Logika(bool),
    Kosong,
    Identitas(String),
    Daftar(Vec<Ekspresi>),
    Kamus(Vec<(String, Ekspresi)>),
    Struktur {
        nama: String,
        bidang: Vec<(String, Ekspresi)>,
    },
    Indeks {
        objek: Box<Ekspresi>,
        indeks: Box<Ekspresi>,
    },
    Alamat(Box<Ekspresi>),
    Deref(Box<Ekspresi>),
    Negasi(Box<Ekspresi>),
    Tidak(Box<Ekspresi>),
    BitTidak(Box<Ekspresi>),
    OperasiBiner {
        kiri: Box<Ekspresi>,
        operator: OperatorBiner,
        kanan: Box<Ekspresi>,
    },
    PanggilFungsi {
        nama: String,
        argumen: Vec<Ekspresi>,
    },
    Kondisional {
        kondisi: Box<Ekspresi>,
        jika_benar: Box<Ekspresi>,
        jika_salah: Box<Ekspresi>,
    },
    FungsiAnonim {
        parameter: Vec<Parameter>,
        blok: Vec<Pernyataan>,
    },
}

#[derive(Debug, Clone)]
pub struct Parameter {
    pub nama: String,
    pub tipe: Option<AnotasiTipe>,
    pub bawaan: Option<Ekspresi>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum OperatorBiner {
    Tambah,
    Kurang,
    Kali,
    Bagi,
    Modulo,
    Pangkat,
    SamaSama,
    TidakSama,
    LebihBesar,
    LebihKecil,
    LebihBesarSama,
    LebihKecilSama,
    Dan,
    Atau,
    GabungKosong,
    BitDan,
    BitAtau,
    BitXor,
    GeserKiri,
    GeserKanan,
}

#[derive(Debug, Clone)]
pub struct KasusPilih {
    pub pola: Vec<Ekspresi>,
    pub blok: Vec<Pernyataan>,
}

#[derive(Debug, Clone)]
pub enum Pernyataan {
    Impor(String),
    DeklarasiStruktur {
        nama: String,
        bidang: Vec<(String, AnotasiTipe)>,
    },
    DeklarasiTetap {
        nama: String,
        tipe: Option<AnotasiTipe>,
        nilai: Ekspresi,
    },
    DeklarasiVariabel {
        nama: String,
        tipe: Option<AnotasiTipe>,
        nilai: Ekspresi,
    },
    UbahVariabel {
        nama: String,
        nilai: Ekspresi,
    },
    UbahIndeks {
        objek: Ekspresi,
        indeks: Ekspresi,
        nilai: Ekspresi,
    },
    UbahDeref {
        penunjuk: Ekspresi,
        nilai: Ekspresi,
    },
    Ekspresi(Ekspresi),
    Jika {
        kondisi: Ekspresi,
        blok_jika: Vec<Pernyataan>,
        blok_selainnya: Option<Vec<Pernyataan>>,
    },
    Pilih {
        nilai: Ekspresi,
        kasus: Vec<KasusPilih>,
        bawaan: Option<Vec<Pernyataan>>,
    },
    Ulang {
        kondisi: Ekspresi,
        blok: Vec<Pernyataan>,
    },
    Untuk {
        inisialisasi: Option<Box<Pernyataan>>,
        kondisi: Option<Ekspresi>,
        langkah: Option<Box<Pernyataan>>,
        blok: Vec<Pernyataan>,
    },
    UntukDalam {
        nama: String,
        nama_indeks: Option<String>,
        iterable: Ekspresi,
        blok: Vec<Pernyataan>,
    },
    DeklarasiFungsi {
        nama: String,
        parameter: Vec<Parameter>,
        tipe_kembali: Option<AnotasiTipe>,
        blok: Vec<Pernyataan>,
    },
    Kembali(Option<Ekspresi>),
    Hentikan,
    Lanjut,
    Coba {
        blok: Vec<Pernyataan>,
        nama_galat: Option<String>,
        blok_tangkap: Option<Vec<Pernyataan>>,
        blok_akhirnya: Option<Vec<Pernyataan>>,
    },
    Lempar(Ekspresi),
    Uji {
        nama: String,
        blok: Vec<Pernyataan>,
    },
}
