use crate::runtime::fungsi::Fungsi;
use std::cell::RefCell;
use std::collections::HashMap;
use std::fmt;
use std::rc::Rc;

/// Nilai runtime yang bisa dipegang oleh variabel Svara.
///
/// `Teks` memakai `Rc<str>` agar penyalinan nilai (misalnya saat masuk ke
/// scope fungsi) tetap murah tanpa menyalin isi string. Koleksi memakai
/// `Rc<RefCell<...>>` supaya bisa diubah di tempat dan disalin dengan murah.
#[derive(Debug, Clone)]
pub enum Nilai {
    Angka(f64),
    Teks(Rc<str>),
    Logika(bool),
    Kosong,
    Daftar(Rc<RefCell<Vec<Nilai>>>),
    Kamus(Rc<RefCell<HashMap<String, Nilai>>>),
    Fungsi(Rc<Fungsi>),
}

impl Nilai {
    pub fn teks(isi: impl AsRef<str>) -> Self {
        Nilai::Teks(Rc::from(isi.as_ref()))
    }

    pub fn daftar(isi: Vec<Nilai>) -> Self {
        Nilai::Daftar(Rc::new(RefCell::new(isi)))
    }

    pub fn kamus(isi: HashMap<String, Nilai>) -> Self {
        Nilai::Kamus(Rc::new(RefCell::new(isi)))
    }

    /// Salinan dalam (deep copy) untuk koleksi, sehingga hasilnya tidak lagi
    /// berbagi isi dengan nilai asal.
    pub fn salin(&self) -> Result<Nilai, String> {
        self.salin_dalam(0)
    }

    fn salin_dalam(&self, kedalaman: usize) -> Result<Nilai, String> {
        if kedalaman > 64 {
            return Err("Galat: struktur koleksi terlalu dalam atau berisi siklus".to_string());
        }

        match self {
            Nilai::Daftar(daftar) => {
                let isi = daftar.borrow();
                let mut hasil = Vec::with_capacity(isi.len());
                for nilai in isi.iter() {
                    hasil.push(nilai.salin_dalam(kedalaman + 1)?);
                }
                Ok(Nilai::daftar(hasil))
            }
            Nilai::Kamus(kamus) => {
                let isi = kamus.borrow();
                let mut hasil = HashMap::with_capacity(isi.len());
                for (kunci, nilai) in isi.iter() {
                    hasil.insert(kunci.clone(), nilai.salin_dalam(kedalaman + 1)?);
                }
                Ok(Nilai::kamus(hasil))
            }
            lain => Ok(lain.clone()),
        }
    }

    pub fn tipe(&self) -> &'static str {
        match self {
            Nilai::Angka(_) => "angka",
            Nilai::Teks(_) => "teks",
            Nilai::Logika(_) => "logika",
            Nilai::Kosong => "kosong",
            Nilai::Daftar(_) => "daftar",
            Nilai::Kamus(_) => "kamus",
            Nilai::Fungsi(_) => "fungsi",
        }
    }

    pub fn panjang(&self) -> Result<usize, String> {
        match self {
            Nilai::Teks(s) => Ok(s.chars().count()),
            Nilai::Daftar(d) => Ok(d.borrow().len()),
            Nilai::Kamus(k) => Ok(k.borrow().len()),
            lain => Err(format!(
                "Galat Tipe: 'panjang' tidak berlaku untuk tipe '{}'",
                lain.tipe()
            )),
        }
    }

    pub fn ambil_indeks(&self, indeks: &Nilai) -> Result<Nilai, String> {
        match self {
            Nilai::Daftar(daftar) => {
                let isi = daftar.borrow();
                let posisi = posisi_indeks(indeks, isi.len(), "daftar")?;
                Ok(isi[posisi].clone())
            }
            Nilai::Teks(teks) => {
                let karakter: Vec<char> = teks.chars().collect();
                let posisi = posisi_indeks(indeks, karakter.len(), "teks")?;
                Ok(Nilai::teks(karakter[posisi].to_string()))
            }
            Nilai::Kamus(kamus) => {
                let kunci = kunci_kamus(indeks);
                Ok(kamus.borrow().get(&kunci).cloned().unwrap_or(Nilai::Kosong))
            }
            lain => Err(format!(
                "Galat Tipe: Nilai bertipe '{}' tidak bisa diindeks",
                lain.tipe()
            )),
        }
    }

    pub fn set_indeks(&self, indeks: &Nilai, nilai: Nilai) -> Result<(), String> {
        match self {
            Nilai::Daftar(daftar) => {
                let mut isi = daftar.borrow_mut();
                let posisi = posisi_indeks(indeks, isi.len(), "daftar")?;
                isi[posisi] = nilai;
                Ok(())
            }
            Nilai::Kamus(kamus) => {
                kamus.borrow_mut().insert(kunci_kamus(indeks), nilai);
                Ok(())
            }
            Nilai::Teks(_) => {
                Err("Galat Tipe: Teks bersifat tetap dan tidak bisa diubah per indeks".to_string())
            }
            lain => Err(format!(
                "Galat Tipe: Nilai bertipe '{}' tidak mendukung penugasan indeks",
                lain.tipe()
            )),
        }
    }

    pub fn dorong(&self, nilai: Nilai) -> Result<(), String> {
        match self {
            Nilai::Daftar(daftar) => {
                daftar.borrow_mut().push(nilai);
                Ok(())
            }
            lain => Err(format!(
                "Galat Tipe: 'dorong' membutuhkan daftar, bukan '{}'",
                lain.tipe()
            )),
        }
    }

    pub fn sisip(&self, indeks: &Nilai, nilai: Nilai) -> Result<(), String> {
        match self {
            Nilai::Daftar(daftar) => {
                let mut isi = daftar.borrow_mut();
                let panjang = isi.len();
                let posisi = posisi_indeks_longgar(indeks, panjang, "daftar")?;
                if posisi > panjang {
                    return Err(format!(
                        "Galat Indeks: Posisi sisip {} di luar batas daftar (panjang {})",
                        indeks, panjang
                    ));
                }
                isi.insert(posisi, nilai);
                Ok(())
            }
            lain => Err(format!(
                "Galat Tipe: 'sisip' membutuhkan daftar, bukan '{}'",
                lain.tipe()
            )),
        }
    }

    pub fn hapus(&self, indeks: &Nilai) -> Result<Nilai, String> {
        match self {
            Nilai::Daftar(daftar) => {
                let mut isi = daftar.borrow_mut();
                let posisi = posisi_indeks(indeks, isi.len(), "daftar")?;
                Ok(isi.remove(posisi))
            }
            lain => Err(format!(
                "Galat Tipe: 'hapus' membutuhkan daftar, bukan '{}'",
                lain.tipe()
            )),
        }
    }

    fn sama_dengan(&self, lain: &Nilai, kedalaman: usize) -> bool {
        if kedalaman > 64 {
            return false;
        }

        match (self, lain) {
            (Nilai::Angka(a), Nilai::Angka(b)) => a == b,
            (Nilai::Teks(a), Nilai::Teks(b)) => a == b,
            (Nilai::Logika(a), Nilai::Logika(b)) => a == b,
            (Nilai::Kosong, Nilai::Kosong) => true,
            (Nilai::Daftar(a), Nilai::Daftar(b)) => {
                Rc::ptr_eq(a, b) || {
                    let a = a.borrow();
                    let b = b.borrow();
                    a.len() == b.len()
                        && a.iter()
                            .zip(b.iter())
                            .all(|(x, y)| x.sama_dengan(y, kedalaman + 1))
                }
            }
            (Nilai::Kamus(a), Nilai::Kamus(b)) => {
                Rc::ptr_eq(a, b) || {
                    let a = a.borrow();
                    let b = b.borrow();
                    a.len() == b.len()
                        && a.iter().all(|(kunci, nilai_a)| {
                            b.get(kunci)
                                .is_some_and(|nilai_b| nilai_a.sama_dengan(nilai_b, kedalaman + 1))
                        })
                }
            }
            (Nilai::Fungsi(a), Nilai::Fungsi(b)) => Rc::ptr_eq(a, b),
            _ => false,
        }
    }

    /// Representasi yang aman dipakai di dalam koleksi (teks memakai kutip).
    pub fn representasi(&self) -> String {
        self.representasi_dalam(0)
    }

    fn representasi_dalam(&self, kedalaman: usize) -> String {
        if kedalaman > 64 {
            return "...".to_string();
        }

        match self {
            Nilai::Teks(teks) => format!("\"{}\"", escape_teks(teks)),
            Nilai::Daftar(daftar) => {
                let isi = daftar.borrow();
                let bagian: Vec<String> = isi
                    .iter()
                    .map(|nilai| nilai.representasi_dalam(kedalaman + 1))
                    .collect();
                format!("[{}]", bagian.join(", "))
            }
            Nilai::Kamus(kamus) => {
                let isi = kamus.borrow();
                let mut kunci: Vec<&String> = isi.keys().collect();
                kunci.sort();
                let bagian: Vec<String> = kunci
                    .into_iter()
                    .map(|k| {
                        format!(
                            "\"{}\": {}",
                            escape_teks(k),
                            isi[k].representasi_dalam(kedalaman + 1)
                        )
                    })
                    .collect();
                format!("{{{}}}", bagian.join(", "))
            }
            lain => lain.to_string(),
        }
    }
}

impl PartialEq for Nilai {
    fn eq(&self, lain: &Self) -> bool {
        self.sama_dengan(lain, 0)
    }
}

impl fmt::Display for Nilai {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Nilai::Angka(n) => {
                if n.fract() == 0.0 && n.is_finite() {
                    write!(f, "{}", *n as i64)
                } else {
                    write!(f, "{}", n)
                }
            }
            Nilai::Teks(s) => write!(f, "{}", s),
            Nilai::Logika(b) => write!(f, "{}", if *b { "benar" } else { "salah" }),
            Nilai::Kosong => write!(f, "kosong"),
            Nilai::Fungsi(fungsi) => write!(f, "<fungsi {}>", fungsi.nama_tampilan()),
            Nilai::Daftar(_) | Nilai::Kamus(_) => write!(f, "{}", self.representasi()),
        }
    }
}

fn escape_teks(teks: &str) -> String {
    let mut hasil = String::with_capacity(teks.len());
    for c in teks.chars() {
        match c {
            '"' => hasil.push_str("\\\""),
            '\\' => hasil.push_str("\\\\"),
            '\n' => hasil.push_str("\\n"),
            '\t' => hasil.push_str("\\t"),
            '\r' => hasil.push_str("\\r"),
            _ => hasil.push(c),
        }
    }
    hasil
}

fn kunci_kamus(indeks: &Nilai) -> String {
    indeks.to_string()
}

fn posisi_indeks(indeks: &Nilai, panjang: usize, konteks: &str) -> Result<usize, String> {
    let posisi = posisi_indeks_longgar(indeks, panjang, konteks)?;
    if posisi >= panjang {
        return Err(format!(
            "Galat Indeks: Indeks {} di luar batas {} (panjang {})",
            indeks, konteks, panjang
        ));
    }
    Ok(posisi)
}

fn posisi_indeks_longgar(indeks: &Nilai, panjang: usize, konteks: &str) -> Result<usize, String> {
    let angka = match indeks {
        Nilai::Angka(n) => *n,
        lain => {
            return Err(format!(
                "Galat Tipe: Indeks {} harus berupa angka, bukan '{}'",
                konteks,
                lain.tipe()
            ));
        }
    };

    if !angka.is_finite() || angka.fract() != 0.0 {
        return Err(format!(
            "Galat Indeks: Indeks {} harus bilangan bulat",
            konteks
        ));
    }

    let posisi = angka as i64;
    let posisi = if posisi < 0 {
        panjang as i64 + posisi
    } else {
        posisi
    };

    if posisi < 0 {
        return Err(format!(
            "Galat Indeks: Indeks {} di luar batas {} (panjang {})",
            indeks, konteks, panjang
        ));
    }

    Ok(posisi as usize)
}
