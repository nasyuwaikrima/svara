//! Inferensi tipe nilai kembali fungsi untuk backend natif M1.
//!
//! Backend M1 belum memiliki anotasi tipe di permukaan bahasa. Karena itu,
//! tipe kembali disimpulkan dari `kembali` di badan fungsi. Parameter tetap
//! bertipe `bilangan` pada tahap ini.
//!
//! Analisis berjalan sampai titik tetap agar fungsi yang saling memanggil
//! tetap bisa disimpulkan. Fungsi tanpa `kembali` eksplisit dianggap
//! mengembalikan `bilangan` (nilai `0`), sama seperti perilaku code generator.

use super::tipe::Tipe;
use crate::bahasa::ast::{Ekspresi, OperatorBiner, Pernyataan};
use crate::diagnostik::Galat;
use std::collections::HashMap;

/// Hasil pemindaian satu fungsi.
#[derive(Default)]
struct HasilKembali {
    tipe: Option<Tipe>,
    ada_kembali: bool,
}

impl HasilKembali {
    fn catat(&mut self, tipe: Tipe, nama: &str) -> Result<(), Galat> {
        self.ada_kembali = true;
        if tipe == Tipe::Kosong {
            return Err(galat(format!(
                "fungsi '{}' tidak bisa mengembalikan nilai kosong; gunakan 'kembali' tanpa nilai",
                nama
            )));
        }
        match self.tipe {
            None => self.tipe = Some(tipe),
            Some(lama) if lama != tipe => {
                return Err(galat(format!(
                    "fungsi '{}' mengembalikan {} dan {}; semua 'kembali' harus bertipe sama",
                    nama,
                    lama.nama(),
                    tipe.nama()
                )));
            }
            Some(_) => {}
        }
        Ok(())
    }
}

fn galat(pesan: impl Into<String>) -> Galat {
    Galat::kompilasi(pesan)
}

/// Simpulkan tipe kembali setiap fungsi tingkat atas.
///
/// `utama` tidak disertakan karena nilai kembaliannya dipakai sebagai kode
/// keluar dan selalu diperlakukan sebagai `bilangan` oleh code generator.
pub(super) fn inferensi(program: &[Pernyataan]) -> Result<HashMap<String, Tipe>, Galat> {
    let mut fungsi = Vec::new();
    for pernyataan in program {
        if let Pernyataan::DeklarasiFungsi {
            nama,
            parameter,
            blok,
        } = pernyataan
            && nama != "utama"
        {
            fungsi.push((nama.as_str(), parameter.as_slice(), blok.as_slice()));
        }
    }

    let mut kembali: HashMap<String, Option<Tipe>> = HashMap::new();
    for (nama, _, _) in &fungsi {
        kembali.insert((*nama).to_string(), None);
    }
    let mut eksplisit: HashMap<String, bool> = HashMap::new();

    loop {
        let mut berubah = false;

        for (nama, parameter, blok) in &fungsi {
            let mut lokal = HashMap::new();
            for parameter in *parameter {
                lokal.insert(parameter.nama.clone(), Some(Tipe::Bilangan));
            }

            let mut hasil = HasilKembali::default();
            analisis_blok(blok, &mut lokal, &kembali, &mut hasil, nama)?;
            eksplisit.insert((*nama).to_string(), hasil.ada_kembali);

            if let Some(tipe) = hasil.tipe {
                let slot = kembali
                    .get_mut(*nama)
                    .expect("setiap fungsi sudah terdaftar");
                match slot {
                    Some(lama) if *lama != tipe => {
                        return Err(galat(format!(
                            "fungsi '{}' mengembalikan {} dan {}; semua 'kembali' harus bertipe sama",
                            nama,
                            lama.nama(),
                            tipe.nama()
                        )));
                    }
                    Some(_) => {}
                    None => {
                        *slot = Some(tipe);
                        berubah = true;
                    }
                }
            }
        }

        if !berubah {
            break;
        }
    }

    let mut hasil = HashMap::new();
    for (nama, _, _) in &fungsi {
        match kembali.get(*nama).copied().flatten() {
            Some(tipe) => {
                hasil.insert((*nama).to_string(), tipe);
            }
            None => {
                if eksplisit.get(*nama).copied().unwrap_or(false) {
                    return Err(galat(format!(
                        "tidak dapat menyimpulkan tipe kembali fungsi '{}'; periksa ekspresi 'kembali'",
                        nama
                    )));
                }
                hasil.insert((*nama).to_string(), Tipe::Bilangan);
            }
        }
    }

    Ok(hasil)
}

fn analisis_blok(
    blok: &[Pernyataan],
    lokal: &mut HashMap<String, Option<Tipe>>,
    kembali: &HashMap<String, Option<Tipe>>,
    hasil: &mut HasilKembali,
    nama_fungsi: &str,
) -> Result<(), Galat> {
    for pernyataan in blok {
        match pernyataan {
            Pernyataan::DeklarasiTetap { nama, nilai }
            | Pernyataan::DeklarasiVariabel { nama, nilai } => {
                let tipe = tipe_ekspresi(nilai, lokal, kembali);
                lokal.insert(nama.clone(), tipe);
            }
            Pernyataan::UbahVariabel { nama, nilai } => {
                let tipe = tipe_ekspresi(nilai, lokal, kembali);
                if let Some(slot) = lokal.get_mut(nama)
                    && slot.is_none()
                {
                    *slot = tipe;
                }
            }
            Pernyataan::Ekspresi(ekspresi) => {
                let _ = tipe_ekspresi(ekspresi, lokal, kembali);
            }
            Pernyataan::Jika {
                kondisi,
                blok_jika,
                blok_selainnya,
            } => {
                let _ = tipe_ekspresi(kondisi, lokal, kembali);
                analisis_blok(blok_jika, lokal, kembali, hasil, nama_fungsi)?;
                if let Some(blok) = blok_selainnya {
                    analisis_blok(blok, lokal, kembali, hasil, nama_fungsi)?;
                }
            }
            Pernyataan::Pilih {
                nilai,
                kasus,
                bawaan,
            } => {
                let _ = tipe_ekspresi(nilai, lokal, kembali);
                for kasus in kasus {
                    for pola in &kasus.pola {
                        let _ = tipe_ekspresi(pola, lokal, kembali);
                    }
                    analisis_blok(&kasus.blok, lokal, kembali, hasil, nama_fungsi)?;
                }
                if let Some(blok) = bawaan {
                    analisis_blok(blok, lokal, kembali, hasil, nama_fungsi)?;
                }
            }
            Pernyataan::Ulang { kondisi, blok } => {
                let _ = tipe_ekspresi(kondisi, lokal, kembali);
                analisis_blok(blok, lokal, kembali, hasil, nama_fungsi)?;
            }
            Pernyataan::Untuk {
                inisialisasi,
                kondisi,
                langkah,
                blok,
            } => {
                if let Some(inisialisasi) = inisialisasi {
                    analisis_blok(
                        std::slice::from_ref(inisialisasi.as_ref()),
                        lokal,
                        kembali,
                        hasil,
                        nama_fungsi,
                    )?;
                }
                if let Some(kondisi) = kondisi {
                    let _ = tipe_ekspresi(kondisi, lokal, kembali);
                }
                if let Some(langkah) = langkah {
                    analisis_blok(
                        std::slice::from_ref(langkah.as_ref()),
                        lokal,
                        kembali,
                        hasil,
                        nama_fungsi,
                    )?;
                }
                analisis_blok(blok, lokal, kembali, hasil, nama_fungsi)?;
            }
            Pernyataan::UntukDalam {
                nama,
                nama_indeks,
                iterable,
                blok,
            } => {
                let _ = tipe_ekspresi(iterable, lokal, kembali);
                lokal.insert(nama.clone(), Some(Tipe::Bilangan));
                if let Some(indeks) = nama_indeks {
                    lokal.insert(indeks.clone(), Some(Tipe::Bilangan));
                }
                analisis_blok(blok, lokal, kembali, hasil, nama_fungsi)?;
            }
            Pernyataan::Kembali(Some(ekspresi)) => {
                hasil.ada_kembali = true;
                if let Some(tipe) = tipe_ekspresi(ekspresi, lokal, kembali) {
                    hasil.catat(tipe, nama_fungsi)?;
                }
            }
            Pernyataan::Kembali(None) => hasil.catat(Tipe::Bilangan, nama_fungsi)?,
            _ => {}
        }
    }

    Ok(())
}

fn tipe_ekspresi(
    ekspresi: &Ekspresi,
    lokal: &HashMap<String, Option<Tipe>>,
    kembali: &HashMap<String, Option<Tipe>>,
) -> Option<Tipe> {
    match ekspresi {
        Ekspresi::Angka(_) => Some(Tipe::Bilangan),
        Ekspresi::Teks(_) => Some(Tipe::Teks),
        Ekspresi::Logika(_) => Some(Tipe::Logika),
        Ekspresi::Kosong => None,
        Ekspresi::Identitas(nama) => lokal.get(nama).copied().flatten(),
        Ekspresi::Negasi(ekspresi) => {
            let tipe = tipe_ekspresi(ekspresi, lokal, kembali);
            match tipe {
                Some(Tipe::Bilangan) | None => Some(Tipe::Bilangan),
                _ => None,
            }
        }
        Ekspresi::Tidak(_) => Some(Tipe::Logika),
        Ekspresi::OperasiBiner {
            kiri,
            operator,
            kanan,
        } => {
            let tipe_kiri = tipe_ekspresi(kiri, lokal, kembali);
            let tipe_kanan = tipe_ekspresi(kanan, lokal, kembali);
            match operator {
                OperatorBiner::Tambah => match (tipe_kiri, tipe_kanan) {
                    (Some(Tipe::Teks), _) | (_, Some(Tipe::Teks)) => Some(Tipe::Teks),
                    (Some(Tipe::Bilangan), Some(Tipe::Bilangan)) => Some(Tipe::Bilangan),
                    _ => None,
                },
                OperatorBiner::Kurang
                | OperatorBiner::Kali
                | OperatorBiner::Bagi
                | OperatorBiner::Modulo
                | OperatorBiner::Pangkat => Some(Tipe::Bilangan),
                OperatorBiner::SamaSama
                | OperatorBiner::TidakSama
                | OperatorBiner::LebihBesar
                | OperatorBiner::LebihKecil
                | OperatorBiner::LebihBesarSama
                | OperatorBiner::LebihKecilSama
                | OperatorBiner::Dan
                | OperatorBiner::Atau => Some(Tipe::Logika),
                OperatorBiner::GabungKosong => None,
            }
        }
        Ekspresi::PanggilFungsi { nama, .. } => match nama.as_str() {
            "cetak" => Some(Tipe::Kosong),
            "panjang" => Some(Tipe::Bilangan),
            "ke_teks" => Some(Tipe::Teks),
            _ => kembali.get(nama).copied().flatten(),
        },
        Ekspresi::Kondisional {
            kondisi: _,
            jika_benar,
            jika_salah,
        } => {
            let benar = tipe_ekspresi(jika_benar, lokal, kembali);
            let salah = tipe_ekspresi(jika_salah, lokal, kembali);
            match (benar, salah) {
                (Some(a), Some(b)) if a == b => Some(a),
                (Some(a), None) => Some(a),
                (None, Some(b)) => Some(b),
                _ => None,
            }
        }
        Ekspresi::Daftar(_)
        | Ekspresi::Kamus(_)
        | Ekspresi::Indeks { .. }
        | Ekspresi::FungsiAnonim { .. } => None,
    }
}
