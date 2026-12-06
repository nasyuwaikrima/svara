use crate::mesin::Mesin;
use std::fs;
use std::io::{self, BufRead, IsTerminal, Read, Write};
use std::path::{Path, PathBuf};

const VERSI: &str = env!("CARGO_PKG_VERSION");

pub fn jalankan() {
    let args: Vec<String> = std::env::args().skip(1).collect();

    if args.is_empty() {
        if io::stdin().is_terminal() {
            repl();
        } else {
            let mut sumber = String::new();
            if let Err(e) = io::stdin().read_to_string(&mut sumber) {
                eprintln!("Galat: gagal membaca stdin: {}", e);
                std::process::exit(1);
            }
            jalankan_berkas(&sumber, None);
        }
        return;
    }

    match args[0].as_str() {
        "-h" | "--help" => cetak_bantuan(),
        "-V" | "--version" => println!("Svara {}", VERSI),
        "repl" => repl(),
        "uji" | "test" => perintah_uji(&args[1..]),
        "init" | "inisialisasi" => perintah_init(&args[1..]),
        "install" | "pasang" => perintah_install(&args[1..]),
        "eval" | "-e" => {
            if args.len() < 2 {
                eprintln!("Galat: '{}' membutuhkan kode Svara", args[0]);
                std::process::exit(2);
            }
            let kode = args[1..].join(" ");
            jalankan_berkas(&kode, None);
        }
        "run" | "jalankan" => {
            let Some(berkas) = args.get(1) else {
                eprintln!("Galat: 'svara run' membutuhkan berkas .svr");
                std::process::exit(2);
            };
            let sumber = baca_berkas(berkas);
            let dasar = Path::new(berkas)
                .parent()
                .map(Path::to_path_buf)
                .filter(|jalur| !jalur.as_os_str().is_empty());
            let argumen = if args.get(2).map(String::as_str) == Some("--") {
                &args[3..]
            } else {
                &args[2..]
            };
            jalankan_berkas_dengan(&sumber, dasar, argumen);
        }
        "check" | "periksa" => {
            let Some(berkas) = args.get(1) else {
                eprintln!("Galat: 'svara check' membutuhkan berkas .svr");
                std::process::exit(2);
            };
            periksa_berkas(berkas);
        }
        "--token" | "--ast" => {
            if args.len() < 2 {
                eprintln!("Galat: '{}' membutuhkan nama berkas .svr", args[0]);
                std::process::exit(2);
            }
            let sumber = baca_berkas(&args[1]);
            if args[0] == "--token" {
                tampilkan_token(&sumber);
            } else {
                tampilkan_ast(&sumber);
            }
        }
        opsi if opsi.starts_with('-') => {
            eprintln!("Galat: opsi tidak dikenal '{}'", opsi);
            eprintln!("Jalankan 'svara --help' untuk melihat penggunaan.");
            std::process::exit(2);
        }
        berkas => {
            let sumber = baca_berkas(berkas);
            let dasar = Path::new(berkas)
                .parent()
                .map(Path::to_path_buf)
                .filter(|jalur| !jalur.as_os_str().is_empty());
            let argumen = if args.get(1).map(String::as_str) == Some("--") {
                &args[2..]
            } else {
                &args[1..]
            };
            jalankan_berkas_dengan(&sumber, dasar, argumen);
        }
    }
}

fn baca_berkas(jalur: &str) -> String {
    match fs::read_to_string(jalur) {
        Ok(sumber) => sumber,
        Err(e) => {
            eprintln!("Galat: gagal membaca berkas '{}': {}", jalur, e);
            std::process::exit(1);
        }
    }
}

fn jalankan_berkas(sumber: &str, jalur_dasar: Option<PathBuf>) {
    jalankan_berkas_dengan(sumber, jalur_dasar, &[]);
}

fn jalankan_berkas_dengan(sumber: &str, jalur_dasar: Option<PathBuf>, argumen: &[String]) {
    let hasil = {
        let mut mesin = match jalur_dasar {
            Some(jalur) => Mesin::dengan_jalur_dasar(jalur),
            None => Mesin::baru(),
        };
        mesin.atur_argumen(argumen.to_vec());
        mesin.jalankan(sumber)
    };

    if let Err(galat) = hasil {
        galat.cetak(sumber);
        std::process::exit(1);
    }
}

fn perintah_install(args: &[String]) {
    let mut folder: Option<PathBuf> = None;
    let mut prefix: Option<PathBuf> = None;
    let mut i = 0;

    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => {
                println!("Penggunaan: svara install [opsi]");
                println!("  --dir <folder>      pasang langsung ke folder ini");
                println!("  --prefix <folder>   pasang ke <folder>/bin");
                println!("Default: $HOME/.local/bin");
                return;
            }
            "--dir" | "--bin-dir" | "-d" => {
                i += 1;
                let Some(nilai) = args.get(i) else {
                    eprintln!("Galat: '{}' membutuhkan nama folder", args[i - 1]);
                    std::process::exit(2);
                };
                folder = Some(PathBuf::from(nilai));
            }
            "--prefix" => {
                i += 1;
                let Some(nilai) = args.get(i) else {
                    eprintln!("Galat: '--prefix' membutuhkan nama folder");
                    std::process::exit(2);
                };
                prefix = Some(PathBuf::from(nilai));
            }
            lain => {
                eprintln!("Galat: argumen install tidak dikenal '{}'", lain);
                eprintln!("Jalankan 'svara install --help'.");
                std::process::exit(2);
            }
        }
        i += 1;
    }

    if folder.is_some() && prefix.is_some() {
        eprintln!("Galat: pakai salah satu, '--dir' atau '--prefix'");
        std::process::exit(2);
    }

    let folder = folder
        .or_else(|| prefix.map(|jalur| jalur.join("bin")))
        .or_else(|| {
            std::env::var_os("HOME")
                .map(PathBuf::from)
                .map(|home| home.join(".local").join("bin"))
        })
        .unwrap_or_else(|| PathBuf::from(".local/bin"));

    match pasang_biner(&folder) {
        Ok(tujuan) => {
            println!("Svara {} terpasang di {}", VERSI, tujuan.display());
            if ada_di_path(&folder) {
                println!("Folder {} sudah ada di PATH.", folder.display());
            } else {
                println!("Tambahkan folder ini ke PATH:");
                println!("  export PATH=\"{}:$PATH\"", folder.display());
                println!("Atau jalankan ./install.sh dari repo untuk mengatur PATH otomatis.");
            }
        }
        Err(pesan) => {
            eprintln!("Galat: gagal memasang Svara: {}", pesan);
            std::process::exit(1);
        }
    }
}

fn ada_di_path(folder: &Path) -> bool {
    let Ok(target) = fs::canonicalize(folder) else {
        return false;
    };

    std::env::var_os("PATH")
        .map(|jalur| {
            std::env::split_paths(&jalur)
                .any(|kandidat| fs::canonicalize(kandidat).is_ok_and(|jalur| jalur == target))
        })
        .unwrap_or(false)
}

fn pasang_biner(folder: &Path) -> Result<PathBuf, String> {
    let sumber = std::env::current_exe()
        .map_err(|e| format!("tidak bisa menemukan biner saat ini: {}", e))?;
    fs::create_dir_all(folder)
        .map_err(|e| format!("tidak bisa membuat folder '{}': {}", folder.display(), e))?;

    let nama = if cfg!(windows) { "svara.exe" } else { "svara" };
    let tujuan = folder.join(nama);

    if let (Ok(asli), Ok(lama)) = (fs::canonicalize(&sumber), fs::canonicalize(&tujuan))
        && asli == lama
    {
        return Ok(tujuan);
    }

    let sementara = folder.join(format!(".svara-{}.tmp", std::process::id()));
    fs::copy(&sumber, &sementara).map_err(|e| format!("tidak bisa menyalin biner: {}", e))?;

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&sementara, fs::Permissions::from_mode(0o755))
            .map_err(|e| format!("tidak bisa mengatur izin biner: {}", e))?;
    }

    if tujuan.exists() {
        fs::remove_file(&tujuan).map_err(|e| format!("tidak bisa mengganti biner lama: {}", e))?;
    }

    if let Err(e) = fs::rename(&sementara, &tujuan) {
        let _ = fs::remove_file(&sementara);
        return Err(format!("tidak bisa menyelesaikan pemasangan: {}", e));
    }

    Ok(tujuan)
}

fn perintah_init(args: &[String]) {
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

fn perintah_uji(args: &[String]) {
    let mut target: Vec<PathBuf> = Vec::new();

    for arg in args {
        match arg.as_str() {
            "-h" | "--help" => {
                println!("Penggunaan: svara uji [berkas|folder ...]");
                println!("Tanpa argumen, Svara mencari uji.svr, lalu folder tests/.");
                return;
            }
            opsi if opsi.starts_with('-') => {
                eprintln!("Galat: opsi uji tidak dikenal '{}'", opsi);
                std::process::exit(2);
            }
            lain => target.push(PathBuf::from(lain)),
        }
    }

    let daftar = if target.is_empty() {
        if Path::new("uji.svr").exists() {
            vec![PathBuf::from("uji.svr")]
        } else if Path::new("tests").is_dir() {
            kumpulkan_berkas_svr(Path::new("tests"))
        } else {
            eprintln!("Galat: tidak ada uji.svr di folder ini");
            eprintln!("Pakai: svara uji <berkas.svr|folder>");
            std::process::exit(2);
        }
    } else {
        let mut daftar = Vec::new();
        for jalur in target {
            if jalur.is_dir() {
                daftar.extend(kumpulkan_berkas_svr(&jalur));
            } else {
                daftar.push(jalur);
            }
        }
        daftar
    };

    if daftar.is_empty() {
        eprintln!("Galat: tidak ada berkas .svr yang bisa diuji");
        std::process::exit(2);
    }

    let banyak = daftar.len() > 1;
    let mut total_lulus = 0;
    let mut total_gagal = 0;
    let mut total_berkas_gagal = 0;

    for berkas in &daftar {
        match jalankan_uji_satu(berkas) {
            Ok((lulus, gagal)) => {
                total_lulus += lulus;
                total_gagal += gagal;
                if gagal > 0 {
                    total_berkas_gagal += 1;
                }
            }
            Err(()) => total_berkas_gagal += 1,
        }
    }

    if banyak {
        println!();
        println!(
            "Total: {} lulus, {} gagal dari {} berkas",
            total_lulus,
            total_gagal,
            daftar.len()
        );
    }

    if total_berkas_gagal > 0 || total_gagal > 0 {
        std::process::exit(1);
    }
}

fn jalankan_uji_satu(berkas: &Path) -> Result<(usize, usize), ()> {
    let sumber = baca_berkas(&berkas.to_string_lossy());
    let dasar = berkas
        .parent()
        .map(Path::to_path_buf)
        .filter(|jalur| !jalur.as_os_str().is_empty());

    let hasil = {
        let mut mesin = match dasar {
            Some(jalur) => Mesin::dengan_jalur_dasar(jalur),
            None => Mesin::baru(),
        };
        mesin.jalankan_uji(&sumber)
    };

    let hasil = match hasil {
        Ok(hasil) => hasil,
        Err(galat) => {
            galat.cetak(&sumber);
            return Err(());
        }
    };

    if hasil.is_empty() {
        eprintln!(
            "Galat: tidak ada blok 'uji' di '{}'. Tambahkan misalnya: uji \"nama\" {{ ... }}",
            berkas.display()
        );
        return Ok((0, 1));
    }

    println!("Menguji {}...", berkas.display());
    let mut gagal = 0;
    for uji in &hasil {
        if uji.lulus {
            println!("  lulus  {}", uji.nama);
        } else {
            gagal += 1;
            println!("  gagal  {}", uji.nama);
            if let Some(pesan) = &uji.pesan {
                for baris in pesan.lines() {
                    println!("         {}", baris);
                }
            }
        }
    }

    let lulus = hasil.len() - gagal;
    println!();
    println!("{} lulus, {} gagal", lulus, gagal);
    Ok((lulus, gagal))
}

/// Kumpulkan berkas `.svr` di dalam folder (rekursif), terurut agar hasil uji
/// deterministik.
fn kumpulkan_berkas_svr(folder: &Path) -> Vec<PathBuf> {
    fn jelajahi(folder: &Path, hasil: &mut Vec<PathBuf>) {
        let Ok(entri) = fs::read_dir(folder) else {
            return;
        };
        for entri in entri.flatten() {
            let jalur = entri.path();
            if jalur.is_dir() {
                jelajahi(&jalur, hasil);
            } else if jalur.extension().is_some_and(|ekstensi| ekstensi == "svr") {
                hasil.push(jalur);
            }
        }
    }

    let mut hasil = Vec::new();
    jelajahi(folder, &mut hasil);
    hasil.sort();
    hasil
}

fn periksa_berkas(jalur: &str) {
    let sumber = baca_berkas(jalur);
    match Mesin::baru().urai(&sumber) {
        Ok(program) => {
            println!("OK: {} ({} pernyataan)", jalur, program.len());
        }
        Err(galat) => {
            galat.cetak(&sumber);
            std::process::exit(1);
        }
    }
}

fn tampilkan_token(sumber: &str) {
    match Mesin::baru().tokenisasi(sumber) {
        Ok(tokens) => {
            for token in &tokens {
                println!(
                    "Baris {:02} | Kolom {:02} | {:?}",
                    token.baris, token.kolom, token.jenis
                );
            }
        }
        Err(galat) => {
            galat.cetak(sumber);
            std::process::exit(1);
        }
    }
}

fn tampilkan_ast(sumber: &str) {
    match Mesin::baru().urai(sumber) {
        Ok(program) => {
            for pernyataan in &program {
                println!("{:#?}", pernyataan);
            }
        }
        Err(galat) => {
            galat.cetak(sumber);
            std::process::exit(1);
        }
    }
}

fn repl() {
    println!("Svara {} — REPL interaktif", VERSI);
    println!("Ketik :bantuan untuk bantuan, :keluar untuk keluar.");
    println!("Ekspresi yang diketik langsung akan ditampilkan hasilnya.\n");

    let stdin = io::stdin();
    let mut mesin = Mesin::baru();
    let mut buffer = String::new();

    loop {
        let prompt = if buffer.trim().is_empty() {
            "svara> "
        } else {
            "   ...> "
        };
        print!("{}", prompt);
        let _ = io::stdout().flush();

        let mut baris = String::new();
        let dibaca = stdin.lock().read_line(&mut baris).unwrap_or(0);

        if dibaca == 0 {
            if !buffer.trim().is_empty() {
                evaluasi_interaktif(&mut mesin, &buffer);
            }
            println!();
            break;
        }

        if buffer.trim().is_empty() {
            match baris.trim() {
                ":keluar" | ":quit" | ":q" => break,
                ":bantuan" | ":help" => {
                    cetak_bantuan_repl();
                    continue;
                }
                "" => continue,
                _ => {}
            }
        }

        buffer.push_str(&baris);

        if seimbang(&buffer) {
            let sumber = std::mem::take(&mut buffer);
            if !sumber.trim().is_empty() {
                evaluasi_interaktif(&mut mesin, &sumber);
            }
        }
    }
}

fn evaluasi_interaktif(mesin: &mut Mesin, sumber: &str) {
    if let Err(galat) = mesin.jalankan_interaktif(sumber) {
        galat.cetak(sumber);
    }
}

/// Deteksi apakah potongan REPL sudah lengkap (kurung/kurawal seimbang dan
/// tidak sedang berada di dalam string atau komentar).
fn seimbang(teks: &str) -> bool {
    let mut kurawal: i32 = 0;
    let mut siku: i32 = 0;
    let mut kurung: i32 = 0;
    let mut dalam_teks = false;
    let mut escape = false;
    let mut komentar_baris = false;
    let mut komentar_blok = false;
    let mut karakter = teks.chars().peekable();

    while let Some(c) = karakter.next() {
        if komentar_baris {
            if c == '\n' {
                komentar_baris = false;
            }
            continue;
        }

        if komentar_blok {
            if c == '*' && karakter.peek() == Some(&'/') {
                karakter.next();
                komentar_blok = false;
            }
            continue;
        }

        if dalam_teks {
            if escape {
                escape = false;
            } else if c == '\\' {
                escape = true;
            } else if c == '"' {
                dalam_teks = false;
            }
            continue;
        }

        match c {
            '"' => dalam_teks = true,
            '/' => match karakter.peek() {
                Some('/') => {
                    karakter.next();
                    komentar_baris = true;
                }
                Some('*') => {
                    karakter.next();
                    komentar_blok = true;
                }
                _ => {}
            },
            '{' => kurawal += 1,
            '}' => kurawal -= 1,
            '[' => siku += 1,
            ']' => siku -= 1,
            '(' => kurung += 1,
            ')' => kurung -= 1,
            _ => {}
        }
    }

    !dalam_teks && !komentar_blok && kurawal <= 0 && siku <= 0 && kurung <= 0
}

fn cetak_bantuan() {
    println!(
        "Svara {} — bahasa pemrograman dinamis berbahasa Indonesia\n\
         \n\
         Penggunaan:\n\
         \x20 svara <berkas.svr>        Jalankan berkas program\n\
         \x20 svara run <berkas.svr>    Jalankan berkas dengan argumen\n\
         \x20 svara eval \"<kode>\"      Jalankan kode langsung\n\
         \x20 svara check <berkas.svr>  Periksa sintaks tanpa menjalankan\n\
         \x20 svara repl                Mulai REPL interaktif\n\
         \x20 svara uji [berkas]        Jalankan blok uji (default: uji.svr)\n\
         \x20 svara init [folder]       Buat kerangka proyek Svara\n\
         \x20 svara install [--dir d]   Pasang biner Svara ke folder\n\
         \x20 svara --token <berkas>    Tampilkan token hasil lexer\n\
         \x20 svara --ast <berkas>      Tampilkan AST hasil parser\n\
         \x20 svara --help              Tampilkan bantuan ini\n\
         \x20 svara --version           Tampilkan versi\n\
         \n\
         Tanpa argumen dan stdin bukan terminal, Svara membaca program dari stdin.\n\
         Contoh: echo 'cetak(\"halo\")' | svara",
        VERSI
    );
}

fn cetak_bantuan_repl() {
    println!(
        "Perintah REPL:\n\
         \x20 :bantuan   tampilkan bantuan ini\n\
         \x20 :keluar    keluar dari REPL (alias :quit, :q)\n\
         \n\
         Tips:\n\
         \x20 - ekspresi seperti 1 + 2 langsung menampilkan hasil\n\
         \x20 - deklarasi fungsi/variabel tetap tersimpan antar baris\n\
         \x20 - blok multi-baris otomatis menunggu kurung kurawal ditutup"
    );
}
