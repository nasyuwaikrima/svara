# Svara

**Svara** adalah bahasa pemrograman dinamis berbahasa Indonesia yang ditulis
dengan Rust. Fokusnya sederhana: sintaks yang enak dibaca, kesalahan yang jelas,
dan runtime yang ringan.

```svara
fungsi sapa(nama) {
    kembali "Halo, " + nama + "!"
}

cetak(sapa("dunia"))
```

```bash
$ svara contoh.svr
Halo, dunia!
```

## Status

- Versi: **0.2.0**
- Model eksekusi: interpreter tree-walking
- Tipe: dinamis (angka, teks, logika, kosong, daftar, kamus)
- Lisensi: MIT

## Fitur

- Variabel mutable (`variabel`) dan konstanta (`tetap`)
- Fungsi, rekursi, parameter, dan scope lokal
- Percabangan `jika` / `selainnya` / `selainnya jika`
- Perulangan `ulang`, `untuk` C-style, dan `untuk ... dalam`
- `hentikan` dan `lanjut`
- Operator aritmetika, perbandingan, logika short-circuit, dan compound assignment
- Daftar `[...]`, kamus `{...}`, indeks (termasuk indeks negatif), dan indeks bersarang
- Penanganan galat `coba` / `tangkap` / `lempar`
- Pustaka bawaan untuk teks, matematika, koleksi, file, waktu, dan angka acak
- Modul `svara:berkas`, `svara:http`, dan impor berkas `.svr` lain
- REPL interaktif dengan state persisten
- Diagnostik berposisi: baris, kolom, cuplikan kode, dan penanda `^`
- Build rilis dengan LTO dan `codegen-units = 1`

## Instalasi

Butuh Rust stable (edition 2024).

```bash
git clone <url-repo-svara>
cd svara
cargo build --release
```

Biner ada di `target/release/svara`. Tambahkan ke `PATH` bila ingin dipanggil
dari mana saja.

## Mulai Cepat

```bash
svara examples/halo.svr
svara examples/koleksi.svr
svara examples/galat.svr
svara repl
```

Menjalankan program dari stdin:

```bash
echo 'cetak("halo dari stdin")' | svara
```

## Sintaks

### Komentar

```svara
// komentar satu baris
# juga komentar satu baris
/* komentar
   beberapa baris */
```

### Variabel dan Konstanta

```svara
variabel umur = 20
umur += 1

tetap nama = "Svara"
// nama = "lain"  // galat: konstanta tidak bisa diubah
```

### Tipe Data

| Tipe    | Contoh                          |
|---------|---------------------------------|
| angka   | `42`, `3.14`, `1_000_000`       |
| teks    | `"halo"`, `"baris\nbaru"`       |
| logika  | `benar`, `salah`                |
| kosong  | `kosong`                        |
| daftar  | `[1, 2, 3]`                     |
| kamus   | `{ nama: "Suyy", umur: 20 }`    |

Escape string yang didukung: `\n`, `\t`, `\r`, `\0`, `\"`, dan `\\`.

### Operator

| Kategori        | Operator                                  |
|-----------------|-------------------------------------------|
| Aritmetika      | `+`, `-`, `*`, `/`, `%`                   |
| Perbandingan    | `==`, `!=`, `<`, `<=`, `>`, `>=`          |
| Logika          | `dan`/`&&`, `atau`/`||`, `tidak`/`!`      |
| Penugasan       | `=`, `+=`, `-=`, `*=`, `/=`, `%=`         |
| Unary           | `-`, `+`, `tidak`/`!`                     |

`+` juga menggabungkan teks, daftar, dan kamus. Operator `dan`/`atau` memakai
short-circuit.

```svara
cetak(2 + 3 * 4)          // 14
cetak(10 % 3)             // 1
cetak(7 >= 7 dan 2 < 3)   // benar
cetak(tidak salah)        // benar
cetak("a" + 1)            // a1
cetak([1] + [2, 3])       // [1, 2, 3]
```

### Percabangan

```svara
variabel nilai = 85

jika nilai >= 90 {
    cetak("A")
} selainnya jika nilai >= 75 {
    cetak("B")
} selainnya {
    cetak("C")
}
```

`bila` adalah alias dari `jika`. Kondisi harus bernilai `benar` atau `salah`;
Svara tidak memakai truthiness implisit.

### Pilih / Kasus

```svara
pilih nilai {
    kasus 1 {
        cetak("satu")
    }
    kasus 2, 3 {
        cetak("dua atau tiga")
    }
    selainnya {
        cetak("nilai lain")
    }
}
```

Setiap `kasus` bisa punya beberapa pola dipisah koma. Blok `selainnya` bersifat
opsional dan hanya dijalankan bila tidak ada pola yang cocok.

### Perulangan

```svara
// while (`selama` adalah alias `ulang`)
variabel i = 0
selama i < 3 {
    cetak(i)
    i += 1
}

// for C-style
untuk variabel j = 0; j < 3; j += 1 {
    cetak(j)
}

// for-in: daftar, teks, atau kamus (iterasi kunci)
untuk buah dalam ["apel", "jeruk"] {
    cetak(buah)
}

// dengan indeks
untuk i, buah dalam ["apel", "jeruk"] {
    cetak(i, buah)
}

untuk huruf dalam "abc" {
    cetak(huruf)
}

// hentikan / lanjut
untuk variabel k = 0; k < 10; k += 1 {
    jika k == 2 { lanjut }
    jika k == 5 { hentikan }
    cetak(k)
}
```

### Fungsi

```svara
fungsi faktorial(n) {
    jika n < 2 {
        kembali 1
    }
    kembali n * faktorial(n - 1)
}

cetak(faktorial(5)) // 120
```

Fungsi memakai scope lokal. Variabel yang dideklarasikan di dalam fungsi, blok
`jika`, atau perulangan tidak bocor ke luar.

### Koleksi dan Indeks

```svara
variabel angka = [10, 20, 30]
cetak(angka[0])    // 10
cetak(angka[-1])   // 30
angka[0] = 99
angka[-1] += 5

variabel orang = { nama: "Suyy", umur: 20 }
cetak(orang["nama"])
cetak(orang.nama)      // akses properti dengan titik
orang["umur"] = 21
orang.umur += 1

cetak(panjang(angka)) // 3
cetak(kunci(orang))   // ["nama", "umur"]
cetak(nilai(orang))   // ["Suyy", 21]
```

Indeks daftar dan teks mendukung angka negatif (dihitung dari akhir). Indeks
kamus yang tidak ada mengembalikan `kosong`. Kunci kamus juga bisa diakses
dengan notasi titik, termasuk untuk penugasan dan indeks bersarang
(`orang.alamat.kota`).

### Penanganan Galat

```svara
fungsi bagi(a, b) {
    jika b == 0 {
        lempar "pembagian dengan nol"
    }
    kembali a / b
}

coba {
    cetak(bagi(10, 0))
} tangkap pesan {
    cetak("Galat:", pesan)
}
```

`coba` menangkap galat runtime, termasuk galat tipe, indeks, dan hasil `lempar`.
Galat dari fungsi yang dipanggil ikut terpropagasi.

## Pustaka Bawaan

### Inti dan Konversi

| Fungsi              | Keterangan                                      |
|---------------------|-------------------------------------------------|
| `cetak(...)`        | Cetak nilai dipisah spasi                       |
| `masukan([prompt])` | Baca satu baris dari stdin                      |
| `panjang(x)`        | Panjang teks, daftar, atau kamus                |
| `tipe(x)`           | Nama tipe nilai                                 |
| `ke_teks(x)`        | Konversi ke teks                                |
| `ke_angka(x)`       | Konversi ke angka                               |
| `ke_logika(x)`      | Konversi ke logika                              |

### Teks

| Fungsi                          | Keterangan                          |
|---------------------------------|-------------------------------------|
| `potong(x, mulai[, akhir])`     | Potong teks atau daftar             |
| `pisah(teks, pemisah)`          | Pecah teks menjadi daftar           |
| `gabung(daftar, pemisah)`       | Gabung daftar menjadi teks          |
| `ganti(teks, lama, baru)`       | Ganti semua kemunculan              |
| `cari(teks_atau_daftar, x)`     | Indeks karakter/item, atau `-1`     |
| `berisi(teks, sub)`             | Apakah teks mengandung sub         |
| `mulai_dengan(teks, awalan)`    | Cek awalan                         |
| `berakhir_dengan(teks, akhiran)`| Cek akhiran                        |
| `pangkas(teks)`                 | Hapus spasi di awal/akhir           |
| `huruf_besar(teks)`             | Ubah ke huruf besar                 |
| `huruf_kecil(teks)`             | Ubah ke huruf kecil                 |

### Matematika dan Waktu

| Fungsi                 | Keterangan                       |
|------------------------|----------------------------------|
| `akar(x)`              | Akar kuadrat                     |
| `pangkat(x, y)`        | x pangkat y                      |
| `bulat(x)`             | Pembulatan terdekat              |
| `lantai(x)`            | Pembulatan ke bawah              |
| `langit(x)`            | Pembulatan ke atas               |
| `mutlak(x)`            | Nilai absolut                    |
| `min(a, b)`            | Nilai minimum                    |
| `maks(a, b)`           | Nilai maksimum                   |
| `acak()`               | Angka acak 0.0 sampai < 1.0      |
| `acak_bulat(a, b)`     | Bilangan bulat acak a sampai b   |
| `waktu()`              | Detik epoch Unix                 |

### Koleksi

| Fungsi                | Keterangan                             |
|-----------------------|----------------------------------------|
| `dorong(daftar, x)`   | Tambah item ke akhir                   |
| `sisip(daftar, i, x)` | Sisip item pada indeks                 |
| `hapus(daftar, i)`    | Hapus dan kembalikan item              |
| `kunci(kamus)`        | Daftar kunci (terurut)                 |
| `nilai(kamus)`        | Daftar nilai sesuai urutan kunci       |
| `salin(x)`            | Salinan dalam (deep copy) koleksi      |
| `ada(x, item)`        | Cek isi daftar, kunci kamus, substring |
| `rentang(a, b[, c])`  | Daftar angka dari `a` sampai sebelum `b` |
| `urutkan(daftar)`     | Salinan terurut (angka atau teks)      |
| `balik(x)`            | Salinan terbalik dari daftar/teks      |
| `jumlah(daftar)`      | Jumlah seluruh angka                   |
| `rata_rata(daftar)`   | Rata-rata angka                        |

## Modul

### `svara:berkas`

```svara
impor "svara:berkas"

berkas_tulis("catatan.txt", "halo")
berkas_tambah("catatan.txt", "\ndunia")
cetak(berkas_baca("catatan.txt"))
cetak(berkas_ada("catatan.txt"))
berkas_hapus("catatan.txt")
cetak(berkas_daftar("."))
```

Fungsi: `berkas_tulis`, `berkas_tambah`, `berkas_baca`, `berkas_ada`,
`berkas_hapus`, `berkas_daftar`.

### `svara:http`

```svara
impor "svara:http"

fungsi tangani(metode, jalur) {
    jika jalur == "/" {
        kembali "Selamat datang di Svara"
    }
    kembali "404 - " + jalur
}

http_server(8080, "tangani")
```

Handler menerima `(metode, jalur)` dan mengembalikan teks respons.

### Berkas `.svr` Lain

```svara
// math.svr
fungsi kuadrat(x) {
    kembali x * x
}

// main.svr
impor "math.svr"
cetak(kuadrat(5))
```

Impor relatif diselesaikan dari folder berkas yang sedang dijalankan, sehingga
modul bisa mengimpor modul lain di subfolder. Setiap berkas hanya dijalankan
sekali, dan impor melingkar diabaikan dengan aman.

## CLI dan REPL

```text
svara <berkas.svr>        Jalankan berkas
svara repl                Mulai REPL
svara --token <berkas>    Tampilkan token lexer
svara --ast <berkas>      Tampilkan AST
svara --help              Bantuan
svara --version           Versi
```

Di REPL, ekspresi langsung ditampilkan hasilnya dan state tersimpan antar baris:

```text
$ svara repl
Svara 0.2.0 — REPL interaktif

svara> 1 + 2
3
svara> variabel x = 5
svara> x * 2
10
svara> :keluar
```

## Sebagai Library

Svara adalah crate library sekaligus biner. API cepatnya:

```rust
// sekali jalan
svara::jalankan_sumber("cetak(\"halo\")", None).unwrap();

// state persisten
let mut mesin = svara::mesin::Mesin::baru();
mesin.jalankan("variabel x = 21").unwrap();
mesin.jalankan("cetak(x * 2)").unwrap();

// hanya urai tanpa eksekusi
let program = svara::urai_sumber("cetak(1 + 2)").unwrap();
```

Untuk kebutuhan lanjutan, lapisan `bahasa` dan `runtime` bisa diakses langsung.

## Diagnostik

Galat leksikal dan sintaks menampilkan posisi serta cuplikan kode:

```text
Galat Sintaks di baris 3, kolom 16: Diharapkan ')' penutup argumen fungsi
 3 |   cetak("besar"
   |                ^
```

## Struktur Proyek

```text
src/
  main.rs              Biner tipis
  lib.rs               API publik
  mesin.rs             Fasad pipeline dan state
  diagnostik.rs        Galat berposisi
  bahasa/
    mod.rs
    token.rs           Jenis token
    lexer.rs           Tokenisasi
    ast.rs             Definisi AST
    parser.rs          Parser recursive-descent
  runtime/
    mod.rs
    nilai.rs           Tipe nilai runtime
    lingkungan.rs      Manajemen scope
    evaluator.rs       Interpreter
    bawaan/
      mod.rs           Registri penangan
      inti.rs          cetak, konversi, tipe
      koleksi.rs       daftar, kamus, rentang
      teks.rs          operasi teks
      matematika.rs    matematika dan acak
      berkas.rs        modul svara:berkas
      http.rs          modul svara:http
      io.rs            output aman broken pipe
      util.rs          validasi argumen
  cli/
    mod.rs             Argumen, berkas/stdin, dan REPL
tests/
  bahasa.rs            Tes integrasi end-to-end
examples/              Contoh program
```

Penjelasan lengkap batas lapisan, invariant, dan resep ekstensi ada di
[ARCHITECTURE.md](ARCHITECTURE.md).

## Performa

Svara memakai interpreter tree-walking yang dioptimalkan:

- `Nilai` memakai `Rc` sehingga penyalinan string/koleksi murah.
- Definisi fungsi disimpan sebagai `Rc` dan tidak dikloning tiap panggilan.
- Profil rilis memakai LTO, satu codegen unit, `panic = "abort"`, dan strip.

Ukur sendiri dengan:

```bash
cargo build --release
time ./target/release/svara examples/benchmark.svr
```

## Pengujian

```bash
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

## Roadmap

- Span posisi untuk galat runtime
- Fungsi sebagai nilai (first-class function) dan closure
- Argumen default dan fungsi variadik
- Optimasi bytecode/VM untuk beban kerja besar
- Dukungan HTTP yang lebih lengkap (routing, header, status code)

## Lisensi

MIT. Lihat [LICENSE](LICENSE).
