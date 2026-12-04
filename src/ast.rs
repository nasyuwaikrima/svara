#[derive(Debug, Clone)]
pub enum Ekspresi {
    Angka(f64),
    Teks(String),
    Logika(bool),
    Identitas(String),
    OperasiBiner {
        kiri: Box<Ekspresi>,
        operator: OperatorBiner,
        kanan: Box<Ekspresi>,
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
    Cetak(Ekspresi),
    Jika {
        kondisi: Ekspresi,
        blok_jika: Vec<Pernyataan>,
        blok_selainnya: Option<Vec<Pernyataan>>,
    },
}
