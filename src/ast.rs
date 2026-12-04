#[derive(Debug, Clone)]
pub enum Ekspresi {
    Angka(f64),
    Teks(String),
    Logika(bool),
    Identitas(String),
    Negasi(Box<Ekspresi>),
    OperasiBiner {
        kiri: Box<Ekspresi>,
        operator: OperatorBiner,
        kanan: Box<Ekspresi>,
    },
    PanggilFungsi {
        nama: String,
        argumen: Vec<Ekspresi>,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub enum OperatorBiner {
    Tambah,
    Kurang,
    Kali,
    Bagi,
    SamaSama,
    TidakSama,
    LebihBesar,
    LebihKecil,
}

#[derive(Debug, Clone)]
pub enum Pernyataan {
    Impor(String),
    DeklarasiTetap {
        nama: String,
        nilai: Ekspresi,
    },
    DeklarasiVariabel {
        nama: String,
        nilai: Ekspresi,
    },
    UbahVariabel {
        nama: String,
        nilai: Ekspresi,
    },
    EkspresiPernyataan(Ekspresi),
    Jika {
        kondisi: Ekspresi,
        blok_jika: Vec<Pernyataan>,
        blok_selainnya: Option<Vec<Pernyataan>>,
    },
    Ulang {
        kondisi: Ekspresi,
        blok: Vec<Pernyataan>,
    },
    DeklarasiFungsi {
        nama: String,
        parameter: Vec<String>,
        blok: Vec<Pernyataan>,
    },
    Kembali(Option<Ekspresi>),
}
