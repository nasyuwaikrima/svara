//! Inferensi tanda tangan dan tipe ekspresi untuk backend natif F2.
//!
//! Anotasi tipe eksplisit diresolusi lebih dahulu. Bila anotasi tidak ada:
//!
//! - tipe parameter disimpulkan dari tipe argumen di setiap titik pemanggilan;
//! - tipe kembali disimpulkan dari ekspresi `kembali` di badan fungsi.
//!
//! Struct didaftarkan sebelum analisis agar tata letak dan medan dapat
//! diresolusi. Analisis berjalan sampai titik tetap agar fungsi yang saling
//! memanggil tetap dapat disimpulkan. Parameter yang tidak pernah dipanggil dan
//! tidak bisa disimpulkan akan memakai `bilangan`, sama seperti perilaku awal
//! backend.

use super::tipe::{PetaStruktur, Tipe, resolusi};
use crate::bahasa::ast::{Ekspresi, KasusPilih, OperatorBiner, Pernyataan};
use crate::diagnostik::Galat;
use std::collections::HashMap;

/// Tanda tangan hasil inferensi untuk satu fungsi.
#[derive(Debug, Clone)]
pub(super) struct TandaTangan {
    pub parameter: Vec<Tipe>,
    pub kembali: Tipe,
}

/// Hasil lengkap inferensi: tanda tangan fungsi dan tipe variabel global.
#[derive(Debug, Clone)]
pub(super) struct HasilInferensi {
    pub fungsi: HashMap<String, TandaTangan>,
    pub global: HashMap<String, Tipe>,
    pub struktur: PetaStruktur,
}

type PetaKembali = HashMap<String, Option<Tipe>>;
type PetaParameter = HashMap<String, Vec<Option<Tipe>>>;

#[derive(Default)]
struct HasilKembali {
    tipe: Option<Tipe>,
    ada_kembali: bool,
}

fn tipe_serasi(a: &Tipe, b: &Tipe) -> bool {
    a.kompatibel_dengan(b) || b.kompatibel_dengan(a)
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
        match &self.tipe {
            None => self.tipe = Some(tipe),
            Some(lama) if !tipe_serasi(lama, &tipe) => {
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

/// Simpulkan tanda tangan setiap fungsi tingkat atas.
///
/// `utama` tidak disertakan karena tidak boleh memiliki parameter dan nilai
/// kembaliannya selalu diperlakukan sebagai kode keluar `bilangan`.
pub(super) fn inferensi(program: &[Pernyataan]) -> Result<HasilInferensi, Galat> {
    let mut struktur: PetaStruktur = HashMap::new();
    for pernyataan in program {
        if let Pernyataan::DeklarasiStruktur { nama, bidang } = pernyataan
            && struktur.insert(nama.clone(), bidang.clone()).is_some()
        {
            return Err(galat(format!(
                "struct '{}' dideklarasikan lebih dari sekali",
                nama
            )));
        }
    }

    let mut fungsi = Vec::new();
    for pernyataan in program {
        if let Pernyataan::DeklarasiFungsi {
            nama,
            parameter,
            blok,
            ..
        } = pernyataan
            && nama != "utama"
        {
            fungsi.push((nama.as_str(), parameter.as_slice(), blok.as_slice()));
        }
    }

    let mut global_urut = Vec::new();
    let mut global_nilai = HashMap::new();
    for pernyataan in program {
        if let Pernyataan::DeklarasiVariabel { nama, nilai, .. }
        | Pernyataan::DeklarasiTetap { nama, nilai, .. } = pernyataan
        {
            global_urut.push(nama.clone());
            global_nilai.insert(nama.clone(), nilai);
        }
    }

    let mut kembali: PetaKembali = HashMap::new();
    let mut parameter: PetaParameter = HashMap::new();
    for (nama, bentuk, _) in &fungsi {
        kembali.insert((*nama).to_string(), None);
        parameter.insert((*nama).to_string(), vec![None; bentuk.len()]);
    }
    let mut global: HashMap<String, Option<Tipe>> = global_urut
        .iter()
        .map(|nama| (nama.clone(), None))
        .collect();

    // Anotasi eksplisit mengalahkan inferensi: parameter dan tipe kembali yang
    // ditulis di permukaan bahasa diresolusi lebih dahulu.
    for pernyataan in program {
        match pernyataan {
            Pernyataan::DeklarasiFungsi {
                nama,
                parameter: bentuk,
                tipe_kembali,
                ..
            } => {
                if nama == "utama" {
                    if let Some(anotasi) = tipe_kembali {
                        let tipe = resolusi(anotasi, &struktur)?;
                        if !matches!(tipe, Tipe::Bilangan | Tipe::Kosong) {
                            return Err(galat(
                                "fungsi 'utama' harus mengembalikan i64 atau kosong",
                            ));
                        }
                    }
                    continue;
                }
                let slot = parameter
                    .get_mut(nama)
                    .ok_or_else(|| galat(format!("fungsi '{}' tidak terdaftar", nama)))?;
                for (indeks, parameter) in bentuk.iter().enumerate() {
                    if let Some(anotasi) = &parameter.tipe {
                        slot[indeks] = Some(resolusi(anotasi, &struktur)?);
                    }
                }
                if let Some(anotasi) = tipe_kembali {
                    kembali.insert(nama.clone(), Some(resolusi(anotasi, &struktur)?));
                }
            }
            Pernyataan::DeklarasiVariabel {
                nama,
                tipe: Some(anotasi),
                ..
            }
            | Pernyataan::DeklarasiTetap {
                nama,
                tipe: Some(anotasi),
                ..
            } => {
                global.insert(nama.clone(), Some(resolusi(anotasi, &struktur)?));
            }
            _ => {}
        }
    }

    // Pemanggilan di tingkat atas (termasuk badan `utama`) juga menentukan
    // tipe parameter, jadi ikut dipindai.
    let mut level_atas = Vec::new();
    for pernyataan in program {
        match pernyataan {
            Pernyataan::DeklarasiFungsi { nama, blok, .. } if nama == "utama" => {
                level_atas.extend(blok.iter());
            }
            Pernyataan::DeklarasiFungsi { .. } | Pernyataan::Impor(_) => {}
            lain => level_atas.push(lain),
        }
    }

    let mut default_diterapkan = false;
    loop {
        let mut berubah = false;

        for (nama, bentuk, blok) in &fungsi {
            let mut lokal = HashMap::new();
            for nama_global in &global_urut {
                lokal.insert(
                    nama_global.clone(),
                    global
                        .get(nama_global)
                        .cloned()
                        .expect("setiap global sudah terdaftar"),
                );
            }
            for (parameter, tipe) in bentuk.iter().zip(
                parameter
                    .get(*nama)
                    .expect("setiap fungsi sudah terdaftar")
                    .iter(),
            ) {
                lokal.insert(parameter.nama.clone(), tipe.clone());
            }

            let mut hasil = HasilKembali::default();
            analisis_blok(
                blok,
                &mut lokal,
                &kembali,
                &mut parameter,
                &struktur,
                &mut hasil,
                nama,
                &mut berubah,
            )?;

            if let Some(tipe) = hasil.tipe {
                let slot = kembali
                    .get_mut(*nama)
                    .expect("setiap fungsi sudah terdaftar");
                match slot {
                    Some(lama) if !tipe_serasi(lama, &tipe) => {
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

            let _ = hasil.ada_kembali;
        }

        let mut lokal_atas: HashMap<String, Option<Tipe>> = HashMap::new();
        for nama_global in &global_urut {
            lokal_atas.insert(
                nama_global.clone(),
                global.get(nama_global).cloned().unwrap_or(None),
            );
        }
        for pernyataan in &level_atas {
            let mut hasil_atas = HasilKembali::default();
            analisis_blok(
                std::slice::from_ref(*pernyataan),
                &mut lokal_atas,
                &kembali,
                &mut parameter,
                &struktur,
                &mut hasil_atas,
                "utama",
                &mut berubah,
            )?;
        }

        for nama_global in &global_urut {
            if let Some(Some(tipe)) = lokal_atas.get(nama_global).cloned() {
                let slot = global
                    .get_mut(nama_global)
                    .expect("setiap global sudah terdaftar");
                match slot {
                    Some(lama) if !tipe_serasi(lama, &tipe) => {
                        return Err(galat(format!(
                            "variabel global '{}' memiliki tipe {} dan {}",
                            nama_global,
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

        if berubah {
            continue;
        }

        if !default_diterapkan {
            default_diterapkan = true;
            let mut ada_default = false;
            for bentuk in parameter.values_mut() {
                for slot in bentuk {
                    if slot.is_none() {
                        *slot = Some(Tipe::Bilangan);
                        ada_default = true;
                    }
                }
            }
            if ada_default {
                continue;
            }
        }

        break;
    }

    let mut hasil_fungsi = HashMap::new();
    for (nama, _bentuk, _) in &fungsi {
        let parameter = parameter
            .get(*nama)
            .expect("setiap fungsi sudah terdaftar")
            .iter()
            .map(|tipe| {
                tipe.clone()
                    .expect("parameter tanpa tipe sudah diberi nilai bawaan")
            })
            .collect();
        let kembali = kembali
            .get(*nama)
            .cloned()
            .flatten()
            .unwrap_or(Tipe::Bilangan);
        hasil_fungsi.insert((*nama).to_string(), TandaTangan { parameter, kembali });
    }

    let mut tipe_global = HashMap::new();
    for nama_global in &global_urut {
        let tipe = global.get(nama_global).cloned().flatten().ok_or_else(|| {
            match global_nilai.get(nama_global) {
                Some(Ekspresi::FungsiAnonim { .. }) => galat(
                    "closure dan fungsi anonim belum didukung backend natif",
                ),
                Some(Ekspresi::Kamus(_)) => galat("kamus belum didukung backend natif"),
                _ => galat(format!(
                    "tidak dapat menyimpulkan tipe variabel global '{}'; beri nilai awal yang jelas",
                    nama_global
                )),
            }
        })?;
        tipe_global.insert(nama_global.clone(), tipe);
    }

    // Fungsi yang punya `kembali` eksplisit tetapi tipenya tetap tak terurai
    // tidak boleh diam-diam dianggap bilangan.
    for (nama, bentuk, blok) in &fungsi {
        let mut lokal = HashMap::new();
        for nama_global in &global_urut {
            lokal.insert(nama_global.clone(), tipe_global.get(nama_global).cloned());
        }
        for (parameter, tipe) in bentuk.iter().zip(
            parameter
                .get(*nama)
                .expect("setiap fungsi sudah terdaftar")
                .iter(),
        ) {
            lokal.insert(parameter.nama.clone(), tipe.clone());
        }
        let mut hasil_kembali = HasilKembali::default();
        let mut berubah = false;
        analisis_blok(
            blok,
            &mut lokal,
            &kembali,
            &mut parameter,
            &struktur,
            &mut hasil_kembali,
            nama,
            &mut berubah,
        )?;
        let ada_anotasi = kembali.get(*nama).cloned().flatten().is_some();
        if hasil_kembali.ada_kembali && hasil_kembali.tipe.is_none() && !ada_anotasi {
            return Err(galat(format!(
                "tidak dapat menyimpulkan tipe kembali fungsi '{}'; periksa ekspresi 'kembali'",
                nama
            )));
        }
    }

    Ok(HasilInferensi {
        fungsi: hasil_fungsi,
        global: tipe_global,
        struktur,
    })
}

#[allow(clippy::too_many_arguments)]
fn analisis_blok(
    blok: &[Pernyataan],
    lokal: &mut HashMap<String, Option<Tipe>>,
    kembali: &PetaKembali,
    parameter: &mut PetaParameter,
    struktur: &PetaStruktur,
    hasil: &mut HasilKembali,
    nama_fungsi: &str,
    berubah: &mut bool,
) -> Result<(), Galat> {
    for pernyataan in blok {
        match pernyataan {
            Pernyataan::DeklarasiTetap { nama, nilai, tipe }
            | Pernyataan::DeklarasiVariabel { nama, nilai, tipe } => {
                kumpulkan_panggilan(
                    nilai,
                    lokal,
                    kembali,
                    parameter,
                    struktur,
                    nama_fungsi,
                    berubah,
                )?;
                let tipe = match tipe {
                    Some(anotasi) => Some(resolusi(anotasi, struktur)?),
                    None => tipe_ekspresi(nilai, lokal, kembali, struktur),
                };
                lokal.insert(nama.clone(), tipe);
            }
            Pernyataan::UbahVariabel { nama, nilai } => {
                kumpulkan_panggilan(
                    nilai,
                    lokal,
                    kembali,
                    parameter,
                    struktur,
                    nama_fungsi,
                    berubah,
                )?;
                let tipe = tipe_ekspresi(nilai, lokal, kembali, struktur);
                if let Some(slot) = lokal.get_mut(nama)
                    && slot.is_none()
                {
                    *slot = tipe;
                }
            }
            Pernyataan::UbahIndeks {
                objek,
                indeks,
                nilai,
            } => {
                kumpulkan_panggilan(
                    objek,
                    lokal,
                    kembali,
                    parameter,
                    struktur,
                    nama_fungsi,
                    berubah,
                )?;
                kumpulkan_panggilan(
                    indeks,
                    lokal,
                    kembali,
                    parameter,
                    struktur,
                    nama_fungsi,
                    berubah,
                )?;
                kumpulkan_panggilan(
                    nilai,
                    lokal,
                    kembali,
                    parameter,
                    struktur,
                    nama_fungsi,
                    berubah,
                )?;
            }
            Pernyataan::UbahDeref { penunjuk, nilai } => {
                kumpulkan_panggilan(
                    penunjuk,
                    lokal,
                    kembali,
                    parameter,
                    struktur,
                    nama_fungsi,
                    berubah,
                )?;
                kumpulkan_panggilan(
                    nilai,
                    lokal,
                    kembali,
                    parameter,
                    struktur,
                    nama_fungsi,
                    berubah,
                )?;
            }
            Pernyataan::Ekspresi(ekspresi) => {
                kumpulkan_panggilan(
                    ekspresi,
                    lokal,
                    kembali,
                    parameter,
                    struktur,
                    nama_fungsi,
                    berubah,
                )?;
            }
            Pernyataan::Jika {
                kondisi,
                blok_jika,
                blok_selainnya,
            } => {
                kumpulkan_panggilan(
                    kondisi,
                    lokal,
                    kembali,
                    parameter,
                    struktur,
                    nama_fungsi,
                    berubah,
                )?;
                analisis_blok(
                    blok_jika,
                    lokal,
                    kembali,
                    parameter,
                    struktur,
                    hasil,
                    nama_fungsi,
                    berubah,
                )?;
                if let Some(blok) = blok_selainnya {
                    analisis_blok(
                        blok,
                        lokal,
                        kembali,
                        parameter,
                        struktur,
                        hasil,
                        nama_fungsi,
                        berubah,
                    )?;
                }
            }
            Pernyataan::Pilih {
                nilai,
                kasus,
                bawaan,
            } => {
                kumpulkan_panggilan(
                    nilai,
                    lokal,
                    kembali,
                    parameter,
                    struktur,
                    nama_fungsi,
                    berubah,
                )?;
                for KasusPilih { pola, blok } in kasus {
                    for pola in pola {
                        kumpulkan_panggilan(
                            pola,
                            lokal,
                            kembali,
                            parameter,
                            struktur,
                            nama_fungsi,
                            berubah,
                        )?;
                    }
                    analisis_blok(
                        blok,
                        lokal,
                        kembali,
                        parameter,
                        struktur,
                        hasil,
                        nama_fungsi,
                        berubah,
                    )?;
                }
                if let Some(blok) = bawaan {
                    analisis_blok(
                        blok,
                        lokal,
                        kembali,
                        parameter,
                        struktur,
                        hasil,
                        nama_fungsi,
                        berubah,
                    )?;
                }
            }
            Pernyataan::Ulang { kondisi, blok } => {
                kumpulkan_panggilan(
                    kondisi,
                    lokal,
                    kembali,
                    parameter,
                    struktur,
                    nama_fungsi,
                    berubah,
                )?;
                analisis_blok(
                    blok,
                    lokal,
                    kembali,
                    parameter,
                    struktur,
                    hasil,
                    nama_fungsi,
                    berubah,
                )?;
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
                        parameter,
                        struktur,
                        hasil,
                        nama_fungsi,
                        berubah,
                    )?;
                }
                if let Some(kondisi) = kondisi {
                    kumpulkan_panggilan(
                        kondisi,
                        lokal,
                        kembali,
                        parameter,
                        struktur,
                        nama_fungsi,
                        berubah,
                    )?;
                }
                if let Some(langkah) = langkah {
                    analisis_blok(
                        std::slice::from_ref(langkah.as_ref()),
                        lokal,
                        kembali,
                        parameter,
                        struktur,
                        hasil,
                        nama_fungsi,
                        berubah,
                    )?;
                }
                analisis_blok(
                    blok,
                    lokal,
                    kembali,
                    parameter,
                    struktur,
                    hasil,
                    nama_fungsi,
                    berubah,
                )?;
            }
            Pernyataan::UntukDalam {
                nama,
                nama_indeks,
                iterable,
                blok,
            } => {
                kumpulkan_panggilan(
                    iterable,
                    lokal,
                    kembali,
                    parameter,
                    struktur,
                    nama_fungsi,
                    berubah,
                )?;
                lokal.insert(nama.clone(), Some(Tipe::Bilangan));
                if let Some(indeks) = nama_indeks {
                    lokal.insert(indeks.clone(), Some(Tipe::Bilangan));
                }
                analisis_blok(
                    blok,
                    lokal,
                    kembali,
                    parameter,
                    struktur,
                    hasil,
                    nama_fungsi,
                    berubah,
                )?;
            }
            Pernyataan::Kembali(Some(ekspresi)) => {
                hasil.ada_kembali = true;
                kumpulkan_panggilan(
                    ekspresi,
                    lokal,
                    kembali,
                    parameter,
                    struktur,
                    nama_fungsi,
                    berubah,
                )?;
                if let Some(tipe) = tipe_ekspresi(ekspresi, lokal, kembali, struktur) {
                    hasil.catat(tipe, nama_fungsi)?;
                }
            }
            // `kembali` tanpa nilai tidak membawa tipe apa pun. Fungsi dengan
            // anotasi `kosong` boleh memakainya; fungsi bertipe lain tetap
            // diperiksa di backend.
            Pernyataan::Kembali(None) => hasil.ada_kembali = true,
            _ => {}
        }
    }

    Ok(())
}

fn kumpulkan_panggilan(
    ekspresi: &Ekspresi,
    lokal: &HashMap<String, Option<Tipe>>,
    kembali: &PetaKembali,
    parameter: &mut PetaParameter,
    struktur: &PetaStruktur,
    nama_fungsi: &str,
    berubah: &mut bool,
) -> Result<(), Galat> {
    match ekspresi {
        Ekspresi::PanggilFungsi { nama, argumen } => {
            for argumen in argumen {
                kumpulkan_panggilan(
                    argumen,
                    lokal,
                    kembali,
                    parameter,
                    struktur,
                    nama_fungsi,
                    berubah,
                )?;
            }

            match parameter.get(nama) {
                Some(bentuk) if bentuk.len() == argumen.len() => {}
                _ => return Ok(()),
            }

            let tipe_argumen: Vec<Option<Tipe>> = argumen
                .iter()
                .map(|argumen| tipe_ekspresi(argumen, lokal, kembali, struktur))
                .collect();

            for (indeks, tipe) in tipe_argumen.iter().enumerate() {
                let Some(tipe) = tipe else {
                    continue;
                };
                let bentuk = parameter
                    .get_mut(nama)
                    .expect("bentuk parameter sudah diperiksa ada");
                match bentuk[indeks].clone() {
                    None => {
                        bentuk[indeks] = Some(tipe.clone());
                        *berubah = true;
                    }
                    Some(lama) if !tipe.kompatibel_dengan(&lama) => {
                        return Err(galat(format!(
                            "parameter ke-{} fungsi '{}' dipanggil dengan tipe {} dan {} di {}",
                            indeks + 1,
                            nama,
                            lama.nama(),
                            tipe.nama(),
                            nama_fungsi
                        )));
                    }
                    Some(_) => {}
                }
            }
        }
        Ekspresi::Daftar(isi) => {
            for ekspresi in isi {
                kumpulkan_panggilan(
                    ekspresi,
                    lokal,
                    kembali,
                    parameter,
                    struktur,
                    nama_fungsi,
                    berubah,
                )?;
            }
        }
        Ekspresi::Kamus(isi) => {
            for (_, ekspresi) in isi {
                kumpulkan_panggilan(
                    ekspresi,
                    lokal,
                    kembali,
                    parameter,
                    struktur,
                    nama_fungsi,
                    berubah,
                )?;
            }
        }
        Ekspresi::Indeks { objek, indeks } => {
            kumpulkan_panggilan(
                objek,
                lokal,
                kembali,
                parameter,
                struktur,
                nama_fungsi,
                berubah,
            )?;
            kumpulkan_panggilan(
                indeks,
                lokal,
                kembali,
                parameter,
                struktur,
                nama_fungsi,
                berubah,
            )?;
        }
        Ekspresi::Negasi(ekspresi)
        | Ekspresi::Tidak(ekspresi)
        | Ekspresi::BitTidak(ekspresi)
        | Ekspresi::Alamat(ekspresi)
        | Ekspresi::Deref(ekspresi) => {
            kumpulkan_panggilan(
                ekspresi,
                lokal,
                kembali,
                parameter,
                struktur,
                nama_fungsi,
                berubah,
            )?;
        }
        Ekspresi::Struktur { bidang, .. } => {
            for (_, ekspresi) in bidang {
                kumpulkan_panggilan(
                    ekspresi,
                    lokal,
                    kembali,
                    parameter,
                    struktur,
                    nama_fungsi,
                    berubah,
                )?;
            }
        }
        Ekspresi::OperasiBiner { kiri, kanan, .. } => {
            kumpulkan_panggilan(
                kiri,
                lokal,
                kembali,
                parameter,
                struktur,
                nama_fungsi,
                berubah,
            )?;
            kumpulkan_panggilan(
                kanan,
                lokal,
                kembali,
                parameter,
                struktur,
                nama_fungsi,
                berubah,
            )?;
        }
        Ekspresi::Kondisional {
            kondisi,
            jika_benar,
            jika_salah,
        } => {
            kumpulkan_panggilan(
                kondisi,
                lokal,
                kembali,
                parameter,
                struktur,
                nama_fungsi,
                berubah,
            )?;
            kumpulkan_panggilan(
                jika_benar,
                lokal,
                kembali,
                parameter,
                struktur,
                nama_fungsi,
                berubah,
            )?;
            kumpulkan_panggilan(
                jika_salah,
                lokal,
                kembali,
                parameter,
                struktur,
                nama_fungsi,
                berubah,
            )?;
        }
        Ekspresi::FungsiAnonim { blok, .. } => {
            let mut lokal_anonim = lokal.clone();
            let mut hasil = HasilKembali::default();
            analisis_blok(
                blok,
                &mut lokal_anonim,
                kembali,
                parameter,
                struktur,
                &mut hasil,
                nama_fungsi,
                berubah,
            )?;
        }
        Ekspresi::Angka(_)
        | Ekspresi::Teks(_)
        | Ekspresi::Logika(_)
        | Ekspresi::Kosong
        | Ekspresi::Identitas(_) => {}
    }

    Ok(())
}

fn tipe_ekspresi(
    ekspresi: &Ekspresi,
    lokal: &HashMap<String, Option<Tipe>>,
    kembali: &PetaKembali,
    struktur: &PetaStruktur,
) -> Option<Tipe> {
    match ekspresi {
        Ekspresi::Angka(_) => Some(Tipe::Bilangan),
        Ekspresi::Teks(_) => Some(Tipe::Teks),
        Ekspresi::Logika(_) => Some(Tipe::Logika),
        Ekspresi::Kosong => None,
        Ekspresi::Identitas(nama) => lokal.get(nama).cloned().flatten(),
        Ekspresi::Negasi(ekspresi) => {
            let tipe = tipe_ekspresi(ekspresi, lokal, kembali, struktur);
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
            let tipe_kiri = tipe_ekspresi(kiri, lokal, kembali, struktur);
            let tipe_kanan = tipe_ekspresi(kanan, lokal, kembali, struktur);
            match operator {
                OperatorBiner::Tambah => match (tipe_kiri, tipe_kanan) {
                    (Some(Tipe::Teks), _) | (_, Some(Tipe::Teks)) => Some(Tipe::Teks),
                    (Some(Tipe::Bilangan), Some(Tipe::Bilangan)) => Some(Tipe::Bilangan),
                    (Some(Tipe::U8), Some(Tipe::Bilangan))
                    | (Some(Tipe::Bilangan), Some(Tipe::U8)) => Some(Tipe::Bilangan),
                    (Some(Tipe::Penunjuk(dalam)), Some(Tipe::Bilangan))
                    | (Some(Tipe::Bilangan), Some(Tipe::Penunjuk(dalam))) => {
                        Some(Tipe::Penunjuk(dalam))
                    }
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
                OperatorBiner::BitDan
                | OperatorBiner::BitAtau
                | OperatorBiner::BitXor
                | OperatorBiner::GeserKiri
                | OperatorBiner::GeserKanan => Some(Tipe::Bilangan),
                OperatorBiner::GabungKosong => None,
            }
        }
        Ekspresi::PanggilFungsi { nama, argumen } => match nama.as_str() {
            "cetak" => Some(Tipe::Kosong),
            "panjang" => Some(Tipe::Bilangan),
            "ke_teks" => Some(Tipe::Teks),
            "gabung" => Some(Tipe::Teks),
            "cari" => Some(Tipe::Bilangan),
            "berisi" | "mulai_dengan" | "berakhir_dengan" => Some(Tipe::Logika),
            "kode_karakter" => Some(Tipe::Bilangan),
            "karakter" => Some(Tipe::Teks),
            "potong" => argumen
                .first()
                .and_then(|argumen| tipe_ekspresi(argumen, lokal, kembali, struktur))
                .filter(|tipe| matches!(tipe, Tipe::Teks | Tipe::Daftar | Tipe::DaftarTeks)),
            "berkas_baca" => Some(Tipe::Teks),
            "berkas_tulis" | "berkas_tambah" | "berkas_ada" => Some(Tipe::Logika),
            "alok" | "mmap" => Some(Tipe::Penunjuk(Box::new(Tipe::U8))),
            "argumen_mentah" | "ke_penunjuk" => Some(Tipe::Penunjuk(Box::new(Tipe::U8))),
            "syscall" | "baca" | "tulis" | "buka" | "tutup" | "chmod" | "jumlah_argumen"
            | "ke_bilangan" => Some(Tipe::Bilangan),
            _ => kembali.get(nama).cloned().flatten(),
        },
        Ekspresi::Kondisional {
            kondisi: _,
            jika_benar,
            jika_salah,
        } => {
            let benar = tipe_ekspresi(jika_benar, lokal, kembali, struktur);
            let salah = tipe_ekspresi(jika_salah, lokal, kembali, struktur);
            match (benar, salah) {
                (Some(a), Some(b)) if a == b => Some(a),
                (Some(a), None) => Some(a),
                (None, Some(b)) => Some(b),
                _ => None,
            }
        }
        Ekspresi::Daftar(isi) => {
            let tipe: Vec<_> = isi
                .iter()
                .map(|ekspresi| tipe_ekspresi(ekspresi, lokal, kembali, struktur))
                .collect();
            if tipe.iter().all(|tipe| *tipe == Some(Tipe::Bilangan)) {
                Some(Tipe::Daftar)
            } else if tipe.iter().all(|tipe| *tipe == Some(Tipe::Teks)) {
                Some(Tipe::DaftarTeks)
            } else {
                None
            }
        }
        Ekspresi::Indeks { objek, indeks } => {
            let tipe_objek = tipe_ekspresi(objek, lokal, kembali, struktur);
            if let Ekspresi::Teks(dicari) = indeks.as_ref() {
                let struktur_nama = match &tipe_objek {
                    Some(Tipe::Struktur(nama)) => Some(nama.clone()),
                    Some(Tipe::Penunjuk(dalam)) => match dalam.as_ref() {
                        Tipe::Struktur(nama) => Some(nama.clone()),
                        _ => None,
                    },
                    _ => None,
                };
                if let Some(nama) = struktur_nama {
                    return struktur
                        .get(&nama)
                        .and_then(|bidang| {
                            bidang
                                .iter()
                                .find(|(nama_bidang, _)| nama_bidang == dicari)
                                .map(|(_, anotasi)| anotasi.clone())
                        })
                        .and_then(|anotasi| resolusi(&anotasi, struktur).ok());
                }
            }
            match tipe_objek {
                Some(Tipe::Daftar) => Some(Tipe::Bilangan),
                Some(Tipe::DaftarTeks) => Some(Tipe::Teks),
                Some(Tipe::Teks) => Some(Tipe::Teks),
                Some(Tipe::Array(_, elemen)) => Some(*elemen),
                Some(Tipe::Penunjuk(dalam)) => match *dalam {
                    Tipe::Array(_, elemen) => Some(*elemen),
                    lain => Some(lain),
                },
                _ => None,
            }
        }
        Ekspresi::BitTidak(ekspresi) => match tipe_ekspresi(ekspresi, lokal, kembali, struktur) {
            Some(Tipe::Bilangan) | None => Some(Tipe::Bilangan),
            _ => None,
        },
        Ekspresi::Alamat(ekspresi) => tipe_ekspresi(ekspresi, lokal, kembali, struktur)
            .map(|tipe| Tipe::Penunjuk(Box::new(tipe))),
        Ekspresi::Deref(ekspresi) => match tipe_ekspresi(ekspresi, lokal, kembali, struktur) {
            Some(Tipe::Penunjuk(dalam)) => Some(*dalam),
            _ => None,
        },
        Ekspresi::Struktur { nama, .. } => {
            if struktur.contains_key(nama) {
                Some(Tipe::Struktur(nama.clone()))
            } else {
                None
            }
        }
        Ekspresi::Kamus(_) | Ekspresi::FungsiAnonim { .. } => None,
    }
}
