//! Perintah `svara init`: membuat kerangka proyek Svara.

use std::fs;
use std::path::PathBuf;

const ISI_MODUL: &str = "// Modul contoh: fungsi yang bisa diimpor berkas lain.
fungsi sapa(nama) {
    kembali \"Halo, \" + nama + \"!\"
}
";

const ISI_UTAMA: &str = "// Titik masuk program.
impor \"modul.svr\"

cetak(sapa(\"dunia\"))
";

const ISI_UJI: &str = "// Uji bawaan Svara. Jalankan dengan: svara uji
impor \"modul.svr\"

uji \"sapa memakai nama\" {
    tegaskan(sapa(\"Svara\") == \"Halo, Svara!\", \"sapa harus memakai nama yang diberikan\")
}
";

const ISI_README: &str = "# Proyek Svara

Dibuat dengan `svara init`.

```bash
svara utama.svr
svara uji
```

- `modul.svr` berisi fungsi yang bisa diimpor.
- `utama.svr` adalah titik masuk program.
- `uji.svr` berisi blok `uji` dan `tegaskan`.
";

pub(super) fn perintah_init(args: &[String]) {
    let mut folder: Option<PathBuf> = None;
    let mut i = 0;

    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => {
                println!("Penggunaan: svara init [folder]");
                println!("Membuat modul.svr, utama.svr, uji.svr, dan README.md.");
                return;
            }
            opsi if opsi.starts_with('-') => {
                eprintln!("Galat: opsi init tidak dikenal '{}'", opsi);
                std::process::exit(2);
            }
            lain => {
                if folder.is_some() {
                    eprintln!("Galat: 'svara init' hanya menerima satu folder");
                    std::process::exit(2);
                }
                folder = Some(PathBuf::from(lain));
            }
        }
        i += 1;
    }

    let folder = folder.unwrap_or_else(|| PathBuf::from("."));
    let penanda = folder.join("utama.svr");

    if penanda.exists() {
        eprintln!(
            "Galat: '{}' sudah ada; folder ini tampaknya sudah berisi proyek Svara",
            penanda.display()
        );
        std::process::exit(1);
    }

    if let Err(e) = fs::create_dir_all(&folder) {
        eprintln!(
            "Galat: tidak bisa membuat folder '{}': {}",
            folder.display(),
            e
        );
        std::process::exit(1);
    }

    let berkas = [
        ("modul.svr", ISI_MODUL),
        ("utama.svr", ISI_UTAMA),
        ("uji.svr", ISI_UJI),
        ("README.md", ISI_README),
    ];

    for (nama, isi) in berkas {
        let jalur = folder.join(nama);
        if let Err(e) = fs::write(&jalur, isi) {
            eprintln!("Galat: tidak bisa menulis '{}': {}", jalur.display(), e);
            std::process::exit(1);
        }
    }

    println!("Proyek Svara dibuat di {}", folder.display());
    println!();
    println!("  cd {}", folder.display());
    println!("  svara utama.svr      # jalankan");
    println!("  svara uji            # jalankan uji");
}
