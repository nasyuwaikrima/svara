# Svara

**Svara** adalah bahasa pemrograman berbahasa Indonesia. Repositori ini kini
**mandiri**: tidak ada kode Rust, Cargo, atau bahasa implementasi lain di
HEAD. Kompilator Svara Core ditulis di Svara sendiri
(`compiler_native/utama.svr`) dan membangun dirinya sendiri dari biner seed
yang diawetkan di `seed/svarac`. Fokusnya sederhana: sintaks yang enak
dibaca, kesalahan yang jelas, dan runtime yang ringan.

```svara
fungsi sapa(nama) {
    kembali "Halo, " + nama + "!"
}

cetak(sapa("dunia"))
```

```bash
$ svara contoh.svr   # interpreter arsip 0.6.0 (histori Git)
Halo, dunia!
```

## Status

- Versi: **0.6.0** (interpreter arsip); kompilator mandiri di HEAD menuju
  **0.7.0** (`svarac --version`)
- Model eksekusi di HEAD: kompilator Svara Core self-hosted → ELF64 x86-64
  statis
- Tipe di Core: statis (`i64`, `u8`, `bool`, pointer, array tetap, struct)
- Lisensi: MIT

> **Status jujur:** Svara sudah self-hosting dan mandiri. `seed/svarac`
> mengompilasi `compiler_native/utama.svr` menjadi `gen2`, dan `gen2`
> mengompilasi sumber yang sama menjadi `gen3` dengan
> `sha256(gen2) == sha256(gen3)`. Interpreter dinamis dan CLI `svara` versi
> sebelumnya kini hanya ada di histori Git (rilis 0.6.0 ke bawah); biner yang
> dibangun dari HEAD adalah `svarac`. Peta jalannya ada di
> [docs/native/README.md](docs/native/README.md).

## Keunggulan

Fitur bahasa dinamis pada daftar berikut adalah warisan interpreter arsip
(rilis 0.6.0, kini di histori Git). Kemampuan kompilator Svara Core di HEAD
diringkas di bagian Kompilator Self-Hosted di bawah.

- **Sintaks Indonesia** yang konsisten, dari `jika` sampai `untuk ... dalam`.
- **Fungsi sebagai nilai dan closure** dengan penangkapan variabel leksikal.
- **Uji bawaan** lewat blok `uji`, `tegaskan`, dan perintah `svara uji`—tanpa
  framework eksternal.
- **Operasi koleksi tingkat tinggi** `peta`, `saring`, `lipat`, dan `panggil`.
- **JSON, Base64, dan hex bawaan** tanpa dependensi eksternal.
- **Server HTTP bawaan** lewat `svara:http`, cukup satu berkas `.svr`.
- **Satu biner tanpa dependensi runtime**, dipasang lewat `./jalankan pasang <folder>`.
- **Kompilasi natif F2** menjadi ELF64 statis tanpa libc, interpreter, runtime
  Svara, atau GNU binutils.
- **Self-hosting penuh:** kompilator Svara Core mengompilasi dirinya sendiri
  (`gen2 == gen3`) tanpa Rust/Cargo di jalur build.
- **Bahasa Core makin lengkap:** literal teks, karakter, dan angka
  (hex/biner), literal array dan struct, perulangan `untuk`, builtin
  `cetak`, berkas, dan `mmap`, serta diagnostik galat berposisi yang
  menggagalkan kompilasi.
- **Cepat:** kompilasi-diri ±13 ms dan biner hasil ±1,7× lebih cepat pada
  benchmark loop aritmetika berkat arena tipe dan codegen tanpa push/pop
  yang tidak perlu.
- **Diagnostik berposisi** dengan cuplikan baris dan penanda kolom.

## Fitur

- Variabel mutable (`variabel`) dan konstanta (`tetap`)
- Fungsi, rekursi, parameter (termasuk nilai bawaan), dan scope lokal
- Fungsi anonim, fungsi sebagai nilai, dan closure leksikal
- Operasi tingkat tinggi `panggil`, `peta`, `saring`, `lipat`, dan pembantu
  koleksi lain seperti `setiap`, `temukan`, `kelompokkan`, dan `urutkan_dengan`
- Percabangan `jika` / `selainnya` / `selainnya jika`, ekspresi ternary, dan
  operator gabung kosong `??`
- Perulangan `ulang`, `untuk` C-style, dan `untuk ... dalam`
- `hentikan` dan `lanjut`
- Operator aritmetika, perbandingan, logika short-circuit, pangkat `**`,
  dan compound assignment (termasuk `**=`)
- Daftar `[...]`, kamus `{...}`, indeks (termasuk indeks negatif), dan indeks bersarang
- Literal dan panggilan multi-baris dengan trailing comma
- Penanganan galat `coba` / `tangkap` / `akhirnya` / `lempar`
- Uji bawaan dengan blok `uji` dan assertion `tegaskan`, `tegaskan_sama`,
  `tegaskan_isi`
- Pustaka bawaan untuk teks, matematika, koleksi, JSON, encoding, sistem, file,
  waktu, dan angka acak
- Modul `svara:berkas`, `svara:http`, dan impor berkas `.svr` lain
- REPL interaktif dengan state persisten
- CLI `eval`, `check`, `run`, `init`, `uji`, `install`, dan `repl`, dengan
  argumen program lewat `argumen()`
- Diagnostik berposisi: baris, kolom, cuplikan kode, dan penanda `^`
- Biner ELF64 statis tanpa libc dan tanpa toolchain eksternal

## Instalasi

HEAD tidak membutuhkan Rust, Cargo, compiler lain, assembler, atau linker.
Yang dibutuhkan hanya biner seed yang sudah diawetkan di `seed/svarac`
(ELF64 x86-64 statis) dan program alat Svara untuk menjalankan bootstrap.

### Cara cepat

Dari folder repo Svara:

```bash
cd ~/svara
./seed/svarac alat/jalankan.svr -o jalankan
./jalankan bangun
./jalankan pasang ~/.local/bin
```

Alat `jalankan` (program Svara) membangun kompilator lewat bootstrap seed
(`seed/svarac` → `gen2` → `gen3`), memeriksa hash seed dan
`sha256(gen2) == sha256(gen3)`, lalu memasang `gen2` sebagai `svarac` ke
folder tujuan. Tidak perlu sudo untuk instalasi per-user. Tambahkan folder
tujuan ke `PATH` bila belum, misalnya:

```bash
export PATH="$HOME/.local/bin:$PATH"
```

Hapus pemasangan dengan `./jalankan hapus ~/.local/bin`.

### Cara manual

```bash
./seed/svarac alat/jalankan.svr -o jalankan
./jalankan bangun
./jalankan uji
./build/native/svarac-gen2 tests/native/fib.svr -o fib
./fib; echo $?
```

Pastikan folder tujuan ada di `PATH`. Biner hasil build juga bisa dipakai
langsung dari `build/native/svarac-gen2` tanpa dipasang.

## Mulai Cepat

```bash
# buat proyek baru
svara init proyek-saya
cd proyek-saya

# jalankan program dan uji
svara utama.svr
svara uji

# contoh bahasa
svara examples/halo.svr
svara examples/closure.svr
svara examples/fitur_baru.svr
svara examples/json.svr
svara uji examples/uji.svr
svara eval "cetak(2 ** 10)"
svara check utama.svr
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
| Aritmetika      | `+`, `-`, `*`, `/`, `%`, `**`              |
| Perbandingan    | `==`, `!=`, `<`, `<=`, `>`, `>=`          |
| Logika          | `dan`/`&&`, `atau`/`||`, `tidak`/`!`      |
| Penugasan       | `=`, `+=`, `-=`, `*=`, `/=`, `%=`, `**=`   |
| Unary           | `-`, `+`, `tidak`/`!`                     |
| Ternary         | `kondisi ? nilai_benar : nilai_salah`     |
| Gabung kosong   | `nilai ?? bawaan`                         |

`+` juga menggabungkan teks, daftar, dan kamus. Operator `dan`/`atau` memakai
short-circuit. `**` mengikat lebih kuat daripada unary dan bersifat
right-associative, sehingga `2 ** 3 ** 2` sama dengan `2 ** 9`.

```svara
cetak(2 + 3 * 4)          // 14
cetak(10 % 3)             // 1
cetak(2 ** 10)            // 1024
cetak(7 >= 7 dan 2 < 3)   // benar
cetak(tidak salah)        // benar
cetak("a" + 1)            // a1
cetak([1] + [2, 3])       // [1, 2, 3]
cetak(10 % 2 == 0 ? "genap" : "ganjil") // genap
cetak(kosong ?? "bawaan") // bawaan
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

Parameter bisa diberi nilai bawaan. Nilai bawaan dievaluasi saat fungsi
dipanggil dan boleh merujuk parameter sebelumnya:

```svara
fungsi sapa(nama, salam = "Halo", tanda = "!") {
    kembali format("{salam}, {nama}{tanda}")
}

cetak(sapa("dunia"))              // Halo, dunia!
cetak(sapa("Svara", "Hai"))       // Hai, Svara!
```

Fungsi memakai scope lokal. Variabel yang dideklarasikan di dalam fungsi, blok
`jika`, atau perulangan tidak bocor ke luar.

### Literal Multi-baris

Daftar, kamus, dan argumen fungsi boleh ditulis lintas baris, termasuk trailing
comma:

```svara
variabel orang = [
    { nama: "Ani", umur: 21 },
    { nama: "Budi", umur: 19 },
]

cetak(
    orang[0].nama,
    orang[1].nama,
)
```

### Fungsi sebagai Nilai dan Closure

Fungsi bisa disimpan di variabel, dikirim sebagai argumen, dan dikembalikan dari
fungsi lain. Fungsi anonim ditulis dengan `fungsi(...) { ... }`.

```svara
fungsi buat_penghitung() {
    variabel n = 0
    kembali fungsi() {
        n += 1
        kembali n
    }
}

variabel penghitung = buat_penghitung()
cetak(penghitung()) // 1
cetak(penghitung()) // 2
```

Closure menangkap variabel leksikal, bukan sekadar nilainya. Perubahan pada
variabel yang ditangkap tetap terlihat oleh closure, dan setiap pemanggilan
`buat_penghitung` punya state sendiri.

```svara
variabel angka = [1, 2, 3, 4, 5]

cetak(peta(angka, fungsi(x) { kembali x * x }))       // [1, 4, 9, 16, 25]
cetak(saring(angka, fungsi(x) { kembali x % 2 == 0 })) // [2, 4]
cetak(lipat(angka, 0, fungsi(total, x) { kembali total + x })) // 15

fungsi terapkan_dua_kali(f, x) {
    kembali f(f(x))
}

cetak(terapkan_dua_kali(fungsi(x) { kembali x + 1 }, 10)) // 12
cetak(panggil(fungsi(a, b) { kembali a * b }, 6, 7))       // 42
```

`tipe(fungsi() { kembali 1 })` menghasilkan `"fungsi"`.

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
} akhirnya {
    cetak("selesai")
}
```

`coba` menangkap galat runtime, termasuk galat tipe, indeks, dan hasil `lempar`.
Galat dari fungsi yang dipanggil ikut terpropagasi. Blok `akhirnya` selalu
dijalankan, baik `coba` berhasil maupun gagal, dan boleh dipakai tanpa
`tangkap`:

```svara
coba {
    cetak("kerja")
} akhirnya {
    cetak("bersih-bersih")
}
```

### Uji Bawaan

Blok `uji` hanya dijalankan oleh `svara uji`, dan dilewati saat program berjalan
biasa. Di dalamnya, `tegaskan(kondisi, "pesan")` melempar galat bila kondisi
salah.

```svara
fungsi tambah(a, b) {
    kembali a + b
}

uji "tambah bilangan" {
    tegaskan(tambah(2, 3) == 5, "2 + 3 harus 5")
}

uji "galat pembagian" {
    coba {
        cetak(10 / 0)
        tegaskan(salah, "pembagian nol seharusnya gagal")
    } tangkap pesan {
        tegaskan(berisi(pesan, "Pembagian dengan nol"), "pesan galat tidak sesuai")
    }
}
```

```bash
svara uji              # mencari uji.svr, lalu folder tests/
svara uji uji.svr
svara uji tests/       # semua .svr di dalam folder, rekursif
```

Setiap blok dijalankan terpisah; satu kegagalan tidak menghentikan uji lainnya.
Perintah keluar dengan kode `1` bila ada uji yang gagal. Selain `tegaskan`,
tersedia `tegaskan_sama(nilai, harapan[, pesan])` dan
`tegaskan_isi(nilai[, pesan])` untuk memeriksa kesamaan dan nilai tidak kosong.

## Pustaka Bawaan

### Inti dan Konversi

| Fungsi                    | Keterangan                                   |
|---------------------------|----------------------------------------------|
| `cetak(...)`              | Cetak nilai dipisah spasi                    |
| `masukan([prompt])`       | Baca satu baris dari stdin                   |
| `panjang(x)`              | Panjang teks, daftar, atau kamus             |
| `tipe(x)`                 | Nama tipe nilai                              |
| `ke_teks(x)`              | Konversi ke teks                             |
| `ke_angka(x)`             | Konversi ke angka                            |
| `ke_logika(x)`            | Konversi ke logika                           |
| `format(template, ...)`   | Isi placeholder `{}`, `{0}`, atau `{nama}`   |
| `argumen()`               | Daftar argumen baris perintah program        |
| `tegaskan(k, pesan)`      | Lempar galat bila `k` bukan `benar`          |
| `tegaskan_sama(a, b[, p])`| Lempar galat bila `a != b`                   |
| `tegaskan_isi(x[, p])`    | Lempar galat bila `x` kosong                 |

Templat `format` mendukung placeholder posisional `{}`, berindeks `{0}`, dan
bernama `{nama}`. Spesifikasi setelah `:` mengatur lebar, perataan, pengisi,
dan presisi angka:

```svara
format("{:.2}", 3.14159)        // "3.14"
format("|{:>6}|{:<6}|", "ab", "ab") // "|    ab|ab    |"
format("{:*^7}", "abc")         // "**abc**"
format("{nama:>8}", { nama: "Svara" }) // "   Svara"
```

Perataan: `<` kiri, `>` kanan, `^` tengah; karakter sebelum perataan menjadi
pengisi. Angka tanpa perataan otomatis rata kanan, teks rata kiri.

### Teks

| Fungsi                          | Keterangan                          |
|---------------------------------|-------------------------------------|
| `potong(x, mulai[, akhir])`     | Potong teks atau daftar             |
| `pisah(teks, pemisah)`          | Pecah teks menjadi daftar           |
| `gabung(daftar, pemisah)`       | Gabung daftar menjadi teks          |
| `ganti(teks, lama, baru)`       | Ganti semua kemunculan              |
| `ganti_sekali(teks, lama, baru)`| Ganti kemunculan pertama            |
| `cari(teks_atau_daftar, x)`     | Indeks karakter/item, atau `-1`     |
| `berisi(teks, sub)`             | Apakah teks mengandung sub         |
| `mulai_dengan(teks, awalan)`    | Cek awalan                         |
| `berakhir_dengan(teks, akhiran)`| Cek akhiran                        |
| `pangkas(teks)`                 | Hapus spasi di awal/akhir           |
| `huruf_besar(teks)`             | Ubah ke huruf besar                 |
| `huruf_kecil(teks)`             | Ubah ke huruf kecil                 |
| `kapital(teks)`                 | Huruf besar di awal                 |
| `judul(teks)`                   | Huruf besar di awal setiap kata     |
| `ulangi(teks, n)`               | Ulang teks sebanyak `n` kali        |
| `hitung(teks, sub)`             | Hitung kemunculan substring         |
| `pad_kiri(teks, lebar[, isi])`  | Tambah padding di kiri              |
| `pad_kanan(teks, lebar[, isi])` | Tambah padding di kanan             |
| `potong_kiri/kanan(teks, n)`    | Buang `n` karakter dari sisi        |
| `pecah_baris(teks)`             | Pecah teks menjadi baris            |
| `kode_karakter(karakter)`       | Kode Unicode karakter               |
| `karakter(kode)`                | Karakter dari kode Unicode          |
| `cocok(teks, pola)`             | Cocokkan pola glob `*` dan `?`      |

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
| `pi()`, `e()`          | Konstanta matematika             |
| `log(x[, basis])`      | Logaritma natural atau basis     |
| `log10(x)`, `eksp(x)`  | Logaritma basis 10, eksponensial |
| `sin/cos/tan(x)`       | Trigonometri (radian)            |
| `asin/acos/atan(x)`    | Invers trigonometri              |
| `atan2(y, x)`          | Sudut dari koordinat             |
| `ke_derajat(x)`        | Radian ke derajat                |
| `ke_radian(x)`         | Derajat ke radian                |
| `faktorial(n)`         | Faktorial bilangan bulat         |
| `gcd(a, b)`, `lcm(a,b)`| FPB dan KPK bilangan bulat       |
| `tanda(x)`             | `-1`, `0`, atau `1`              |
| `batasi(x, a, b)`      | Batasi `x` ke rentang `[a, b]`   |
| `pecahan(x)`           | Bagian desimal                   |
| `acak()`               | Angka acak 0.0 sampai < 1.0      |
| `acak_bulat(a, b)`     | Bilangan bulat acak a sampai b   |
| `acak_pilih(daftar)`   | Pilih satu item acak             |
| `waktu()`              | Detik epoch Unix                 |
| `waktu_mili()`         | Milidetik epoch Unix             |
| `tanggal_utc(detik)`   | Komponen tanggal UTC sebagai kamus |

`tanggal_utc` mengembalikan kamus berisi `tahun`, `bulan`, `hari`, `jam`,
`menit`, `detik`, `hari_minggu`, `hari_tahun`, `teks` (ISO 8601), dan `zona`.
Konversi memakai kalender Gregorian proleptik tanpa dependensi eksternal.

### Koleksi

| Fungsi                | Keterangan                             |
|-----------------------|----------------------------------------|
| `dorong(daftar, x)`   | Tambah item ke akhir                   |
| `sisip(daftar, i, x)` | Sisip item pada indeks                 |
| `hapus(daftar, i)`    | Hapus dan kembalikan item              |
| `pertama/terakhir(x)` | Item pertama atau terakhir             |
| `maksimum/minimum(x)` | Nilai terbesar atau terkecil           |
| `unik(daftar)`        | Item unik dengan urutan asli           |
| `ratakan(daftar)`     | Ratakan daftar bersarang satu level    |
| `irisan/gabungan/selisih` | Operasi himpunan antar daftar      |
| `zip(a, b)`           | Pasangkan item menjadi `[a, b]`        |
| `enumerasi(daftar)`   | Pasangan `[indeks, item]`              |
| `ambil(daftar, n)`    | `n` item pertama                       |
| `buang(daftar, n)`    | Buang `n` item pertama                 |
| `partisi(daftar, n)`  | Pecah menjadi potongan berukuran `n`   |
| `frekuensi(daftar)`   | Kamus jumlah kemunculan tiap item      |
| `indeks_semua(d, x)`  | Semua indeks tempat `x` muncul         |
| `putar(daftar, n)`    | Putar item ke kiri sejauh `n`          |
| `kunci(kamus)`        | Daftar kunci (terurut)                 |
| `nilai(kamus)`        | Daftar nilai sesuai urutan kunci       |
| `ambil_kunci(m, k[, d])` | Ambil kunci dengan nilai bawaan     |
| `hapus_kunci(m, k)`   | Hapus kunci dan kembalikan nilainya    |
| `gabung_kamus(a, b)`  | Gabung dua kamus, kanan menang         |
| `entri(kamus)`        | Daftar pasangan `[kunci, nilai]`       |
| `dari_entri(daftar)`  | Bentuk kamus dari daftar pasangan      |
| `salin(x)`            | Salinan dalam (deep copy) koleksi      |
| `ada(x, item)`        | Cek isi daftar, kunci kamus, substring |
| `rentang([a,] b[, c])`| Daftar angka; `rentang(n)` = `0..n`    |
| `urutkan(daftar)`     | Salinan terurut (angka atau teks)      |
| `balik(x)`            | Salinan terbalik dari daftar/teks      |
| `jumlah(daftar)`      | Jumlah seluruh angka                   |
| `rata_rata(daftar)`   | Rata-rata angka                        |

### Fungsi Tingkat Tinggi

| Fungsi                      | Keterangan                                      |
|-----------------------------|-------------------------------------------------|
| `panggil(f, ...arg)`        | Panggil fungsi dengan argumen dinamis           |
| `peta(koleksi, f)`          | Daftar hasil `f(item)`                          |
| `saring(koleksi, f)`        | Daftar item yang `f(item)` bernilai `benar`     |
| `lipat(koleksi, awal, f)`   | Lipat koleksi dengan `f(akumulasi, item)`       |
| `setiap(koleksi, f)`        | Apakah semua item lolos predikat                |
| `temukan(koleksi, f)`       | Item pertama yang lolos, atau `kosong`          |
| `temukan_indeks(koleksi, f)`| Indeks pertama yang lolos, atau `-1`            |
| `hitung_saring(koleksi, f)` | Jumlah item yang lolos                          |
| `ambil_selama(koleksi, f)`  | Ambil item selama predikat benar                |
| `buang_selama(koleksi, f)`  | Buang item selama predikat benar                |
| `peta_datar(koleksi, f)`    | `peta` lalu ratakan hasil                       |
| `urutkan_dengan(koleksi, f)`| Urutkan berdasarkan kunci `f(item)`             |
| `kelompokkan(koleksi, f)`   | Kamus grup berdasarkan hasil `f(item)`          |
| `peta_kamus(kamus, f)`      | Kamus baru dari `f(kunci, nilai)`               |
| `saring_kamus(kamus, f)`    | Kamus berisi entri yang `f(kunci, nilai)` benar |

`f` boleh berupa fungsi bernama, fungsi anonim, atau closure.

### JSON dan Encoding

| Fungsi                  | Keterangan                                |
|-------------------------|-------------------------------------------|
| `json_urai(teks)`       | Urai teks JSON menjadi nilai Svara        |
| `json_tulis(nilai)`     | Serialisasi nilai menjadi JSON ringkas    |
| `json_tulis_indah(nilai)`| Serialisasi JSON dengan indentasi        |
| `base64_encode(teks)`   | Encode teks UTF-8 ke Base64               |
| `base64_decode(teks)`   | Decode Base64 menjadi teks                |
| `hex_encode(teks)`      | Encode teks UTF-8 ke hex                  |
| `hex_decode(teks)`      | Decode hex menjadi teks                   |
| `url_encode(teks)`      | Percent-encode teks untuk URL             |
| `url_decode(teks)`      | Decode percent-encoding (`+` jadi spasi)  |

### Sistem

| Fungsi                              | Keterangan                          |
|-------------------------------------|-------------------------------------|
| `lingkungan_ambil(kunci[, bawaan])` | Baca variabel lingkungan            |
| `lingkungan_semua()`                | Semua variabel lingkungan sebagai kamus |
| `tidur(milidetik)`                  | Tunda eksekusi                      |
| `nama_os()`                         | Nama sistem operasi                 |
| `arsitektur()`                      | Arsitektur CPU                      |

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
`berkas_hapus`, `berkas_daftar`, `berkas_info`, `berkas_buat_folder`,
`berkas_hapus_folder`, `berkas_hapus_pohon`, `berkas_salin`, `berkas_pindah`,
`berkas_nama`, `berkas_folder`, `berkas_ekstensi`, dan `berkas_gabung`.

`berkas_info` mengembalikan kamus berisi `jalur`, `ada`, `nama`, `folder`,
`ekstensi`, dan bila ada `jenis`, `ukuran`, serta `waktu_ubah`.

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

Handler menerima `(metode, jalur)` dan bisa mengembalikan:

- teks: body dengan status `200`
- `[status, body]`
- kamus `{status: 201, headers: {"Content-Type": "application/json"}, body: "..."}`;
  `tipe_konten` bisa dipakai sebagai jalan pintas header.

```svara
fungsi tangani(metode, jalur) {
    jika jalur == "/api" {
        kembali {
            status: 201,
            tipe_konten: "application/json",
            body: json_tulis({ ok: benar }),
        }
    }
    kembali [404, "tidak ditemukan"]
}
```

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

> Tabel berikut adalah CLI interpreter arsip. Dari HEAD, biner yang dibangun
> adalah `svarac <input.svr> -o <output>` (kompilator Svara Core); lihat
> bagian Kompilator Self-Hosted di bawah.

```text
svara <berkas.svr> [arg ...]  Jalankan berkas
svara run <berkas.svr> [arg ...]  Jalankan berkas dengan argumen eksplisit
svara eval "<kode>"           Jalankan kode langsung
svara check <berkas.svr>      Periksa sintaks tanpa menjalankan
svara native <berkas.svr> [-o <biner>]  Kompilasi ke ELF64 statis (F2)
svara repl                    Mulai REPL
svara uji [berkas|folder ...] Jalankan blok uji (default: uji.svr, lalu tests/)
svara init [folder]           Buat kerangka proyek Svara
svara install [--dir|--prefix <d>]  Pasang biner (default: ~/.local/bin)
svara --token <berkas>        Tampilkan token lexer
svara --ast <berkas>          Tampilkan AST
svara --help                  Bantuan
svara --version               Versi
```

Argumen setelah nama berkas tersedia lewat `argumen()`. Gunakan `--` bila
argumen program diawali tanda hubung:

```bash
svara skrip.svr halo dunia
svara run skrip.svr -- --verbose -n 3
```

`svara init` membuat `modul.svr`, `utama.svr`, `uji.svr`, dan `README.md` yang
langsung bisa dijalankan. Alias Indonesia yang tersedia: `jalankan` untuk `run`,
`periksa` untuk `check`, `natif` untuk `native`, `pasang` untuk `install`,
`inisialisasi` untuk `init`, dan `test` untuk `uji`.

Di REPL, ekspresi langsung ditampilkan hasilnya dan state tersimpan antar baris:

```text
$ svara repl
Svara 0.6.0 — REPL interaktif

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
Galat Sintaks di baris 4, kolom 1: Diharapkan ')' penutup argumen fungsi
 4 | }
   | ^
```

## Struktur Proyek

```text
seed/
  svarac               Biner seed gen1 yang diawetkan (titik awal bootstrap)
compiler_native/
  utama.svr            Kompilator Svara Core self-hosted (lexer, parser,
                       inferensi tipe, codegen x86-64, penulis ELF64)
  README.md            Kontrak dan status kompilator self-hosted
tests/native/          Corpus Svara Core (dikompilasi gen2/gen3, kode
                       keluar diperiksa mode uji alat/jalankan.svr)
examples/              Contoh program Svara Script era interpreter
docs/native/           Spesifikasi, bootstrap, dan gerbang fase
alat/
  jalankan.svr         Alat bootstrap Svara: bangun, uji, pasang, hapus
```

Struktur `src/` (lexer, parser, runtime/evaluator, backend natif, dan CLI
interpreter dalam Rust) hanya tersisa di histori Git sebelum commit
pengarsipan F5.

Penjelasan lengkap batas lapisan, invariant, dan resep ekstensi ada di
[ARCHITECTURE.md](ARCHITECTURE.md).

## Performa

Interpreter tree-walking arsip (0.6.0) tidak lagi dibangun dari HEAD, jadi
angka performa lamanya tidak berlaku untuk `svarac`. Kompilator self-hosted
mengompilasi dirinya sendiri (±80 KB sumber) dalam orde puluhan milidetik:

```bash
./seed/svarac alat/jalankan.svr -o jalankan && ./jalankan bangun
time ./build/native/svarac-gen2 compiler_native/utama.svr -o build/native/svarac-uji
```

## Pengujian

```bash
./seed/svarac alat/jalankan.svr -o jalankan
./jalankan bangun   # bootstrap + verifikasi sha256(gen2) == sha256(gen3)
./jalankan uji      # corpus tests/native/ pada gen2 dan gen3
```

Mode `uji` pada `alat/jalankan.svr` mengompilasi setiap program di
`tests/native/` dengan gen2 dan gen3, memeriksa binernya identik byte demi
byte, lalu menjalankan keduanya dan membandingkan kode keluar. Dua program
negatif (`harus_gagal`, `komentar_jahat`) mengunci bahwa sumber yang salah
ditolak kompilator, bukan menghasilkan biner sampah. CI juga menegaskan
tidak ada berkas `.rs`,
`.sh`, atau `Makefile` tersisa di repo.

## Kompilator Self-Hosted (F3–F5)

`svarac` mengompilasi Svara Core menjadi assembly x86-64, menulis binernya
sendiri, lalu menghasilkan ELF64 statis tanpa libc, interpreter, runtime
Svara, assembler, atau linker eksternal:

```bash
./build/native/svarac-gen2 tests/native/fib.svr -o fib
./fib; echo $?
file fib      # ELF 64-bit LSB executable, x86-64, statically linked
```

Biner hasil memakai syscall Linux langsung untuk `write`, `exit`, `read`,
`open`, `close`, dan `mmap`; tidak ada interpreter dinamis di dalamnya.
Kompilator di HEAD adalah `compiler_native/utama.svr` yang dibangun dari
`seed/svarac`; daftar fitur panjang di bawah ini adalah kemampuan backend
seed F2 era Rust (arsip) yang menjadi tolok ukur paritas, sedangkan subset
yang dijamin oleh kompilator self-hosted adalah yang dipakai
`compiler_native/utama.svr` dan corpus `tests/native/` (lihat
[svara-core.md](docs/native/svara-core.md)).

### Yang didukung `svarac` di HEAD (Svara Core 0.7.0)

- Tipe `i64`, `u8`, `bool`, `*T`, `[N]T`, struct, dan `kosong`; variabel
  tanpa anotasi tipenya disimpulkan dari inisialisasi.
- Literal teks `"..."` sebagai `*u8` terminasi-nol (escape `\n`, `\t`,
  `\r`, `\0`, `\"`, `\\`, `\'`, `\xHH`), literal karakter ASCII `'a'`, dan
  literal angka desimal, `0x...`, `0b...`, serta pemisah `_` (`1_000_000`).
- Literal array tetap `[1, 2, 3]` (jumlah elemen harus cocok dengan tipe
  anotasi/parameter), deklarasi array tanpa inisialisasi (nol), indeks
  array dan penunjuk `p[i]`, serta penugasan majemuk `+=`, `-=`, `*=`,
  `/=`, `%=`.
- Literal struct `Titik { x: 1, y: 2 }` (semua bidang wajib, urutan
  bebas), dan operator alamat `&x`, `&a[i]`, `&s.bidang` yang benar.
- Perulangan `selama` dan `untuk init; kondisi; langkah { ... }` dengan
  `hentikan`/`lanjut`; variabel init `untuk` terkurung dalam perulangan.
- Builtin: `cetak` (teks `*u8` apa adanya; bilangan desimal + newline),
  `baca`, `tulis`, `buka`, `tutup`, `keluar`, `mmap`, `syscall`,
  `ke_penunjuk`, `ke_bilangan`, `jumlah_argumen`, dan `argumen_mentah`.
- CLI `svarac <masuk.svr> -o <keluar>`, `svarac --help`, dan
  `svarac --version`. Galat lekser/parser keluar `10`/`11` dengan baris
  dan kolom; galat tipe/codegen keluar `13` — tidak ada biner yang ditulis
  untuk sumber yang ditolak.

Batasan yang masih eksplisit: satu unit kompilasi (belum ada impor
multi-berkas), operator `+` pada teks bukan penggabungan, literal array
sebagai nilai `kembali` langsung belum didukung (kembalikan variabelnya),
dan fitur dinamis interpreter (daftar/kamus dinamis, closure, `pilih`,
ternary) tetap di luar Core.

### Yang didukung backend seed F2 (arsip Rust)

- `variabel` dan `tetap` bertipe `i64`, `u8`, `bool`, atau `teks`; anotasi
  tipe eksplisit `: T`, `*T`, `[N]T`, dan struct juga diterima.
- Aritmetika `i64`: `+ - * / % **`, negasi, dan pembagian bulat.
- Perbandingan serta logika `dan`, `atau`, `tidak`.
- `jika`/`selainnya`, `selama`, `untuk`, `pilih`, `hentikan`, dan `lanjut`.
- `untuk ... dalam rentang(...)` dengan langkah positif, negatif, atau bawaan,
  serta `untuk ... dalam daftar` (dengan snapshot dan indeks opsional).
- Fungsi dengan maksimal 6 parameter bertipe `i64`/`u8`/`bool`/`teks`, pointer,
  array tetap, struct, atau daftar, serta rekursi (System V AMD64). Anotasi
  parameter dan tipe kembali opsional; tanpa anotasi, tipe disimpulkan dari
  argumen dan `kembali`.
- `cetak` untuk bilangan, logika, teks, daftar bilangan, dan daftar teks.
- `panjang(teks)` serta perbandingan teks `==`, `!=`, `<`, `>`, `<=`, `>=`
  (berbasis byte UTF-8).
- Indeks teks `s[i]` (berbasis karakter, indeks negatif didukung),
  `kode_karakter(teks)`, dan `karakter(kode)` untuk pemrosesan Unicode.
- Penggabungan teks dengan nilai `teks`, `bilangan`, atau `logika` melalui
  konversi `ke_teks` dan arena bump allocator statis 1 MiB di `.bss`.
- Daftar homogen `[...]` di arena, baik daftar bilangan maupun daftar teks:
  `panjang`, indeks baca/tulis, indeks negatif, `potong`, dan iterasi
  `untuk ... dalam`; `cetak` menampilkan `[1, 2, 3]`/`["a", "b"]` seperti
  interpreter.
- `untuk ... dalam teks` mengiterasi per karakter Unicode (dengan indeks
  opsional), sama seperti interpreter.
- `gabung(daftar_teks, pemisah)` menyatukan daftar teks dengan pemisah,
  termasuk daftar kosong dan elemen kosong.
- `berisi`, `mulai_dengan`, `berakhir_dengan`, dan `cari` untuk pemeriksaan
  serta pencarian teks; `cari` mengembalikan indeks karakter atau `-1`.
- Variabel global di level atas (termasuk `tetap`) yang dapat dibaca dan
  diubah dari fungsi; dengan `fungsi utama()` global diinisialisasi sebelum
  `utama` dipanggil.
- `potong(teks|daftar, mulai[, akhir])` berbasis karakter untuk teks dan
  elemen untuk daftar, dengan indeks negatif seperti interpreter.
- Modul `svara:berkas` untuk `berkas_baca`, `berkas_tulis`, `berkas_tambah`,
  dan `berkas_ada` melalui syscall Linux langsung.
- Anotasi tipe eksplisit `: i64`, `: u8`, `: bool`, `*T`, dan `[N]T` pada
  variabel, parameter, dan nilai kembali.
- `struct` dengan literal, akses dan ubah bidang, struct bersarang, serta
  auto-deref bidang melalui `*T`.
- Pointer `&`, dereference `*`, penugasan `*p = v`, `&arr[i]`, `&s.field`, dan
  aritmetika pointer yang diskalakan menurut ukuran elemen.
- Array panjang tetap `[N]T`: literal, inisialisasi nol, indeks baca/tulis, dan
  alamat elemen.
- `alok(ukuran)` untuk arena umum, `syscall` mentah, serta pembungkus `baca`,
  `tulis`, `buka`, `tutup`, dan `mmap`.
- Operator bitwise `&`, `|`, `^`, `~` dan geser logis `<<`, `>>`.
- `fungsi utama()` sebagai titik masuk; nilai kembaliannya menjadi kode keluar.
- Biner deterministik: dua kompilasi sumber yang sama menghasilkan byte identik
  pada mesin yang sama. Emitter internal menulis header dan segmen ELF tanpa
  timestamp atau path sementara.

### Batasan backend seed F2 (arsip Rust)

- Daftar harus homogen: semua elemen `bilangan` atau semua `teks`; daftar
  campuran ditolak. Kamus, closure, `coba`/`tangkap`, modul selain
  `svara:berkas`, dan `untuk ... dalam` selain `rentang(...)`/daftar juga
  ditolak dengan galat kompilasi yang jelas.
- Anotasi parameter dan nilai kembali bersifat opsional. Tanpa anotasi, tipe
  disimpulkan dari semua titik pemanggilan dan harus konsisten; nilai kembali
  boleh `bilangan`, `logika`, `teks`, `daftar`, atau `daftar teks`. Fungsi yang
  saling memanggil diselesaikan sampai titik tetap.
- Literal bilangan dibatasi `|x| <= 2^53` agar tepat direpresentasikan `f64`
  di AST.
- **Semantik angka berbeda dari interpreter.** Interpreter memakai `f64`,
  sedangkan natif memakai `i64`. Karena itu `7 / 2` bernilai `3` (bukan `3.5`)
  dan `2 ** -1` bernilai `1` (bukan `0.5`) pada biner natif. Pembagian dan
  modulo bulat memotong ke arah nol.
- Pembagian nol menghentikan program dengan pesan galat dan kode keluar `1`.
- Perbandingan lintas tipe (misalnya `1 == benar`) ditolak saat kompilasi.
  Interpreter dinamis menganggap nilai bertipe berbeda tidak sama; Core memilih
  galat tipe agar tidak ada perbandingan yang diam-diam salah.
- Arena umum berukuran tetap 1 MiB, dipakai bersama teks, daftar, struct,
  array, dan `alok`. Arena hanya bertambah dan tidak memiliki `bebas`; alokasi
  yang melebihi kapasitas menghentikan program dengan kode keluar `1`.
- Indeks array tetap tidak diperiksa batasnya saat runtime; pemanggil wajib
  memastikan indeks berada di dalam `[0, N)`. Indeks daftar dan teks tetap
  diperiksa.
- Emitter ELF menulis satu segmen `PT_LOAD` RWX tanpa section header, simbol,
  atau informasi debug. Ini cukup untuk biner statis yang dapat diaudit, bukan
  untuk debugger tingkat sumber.

### Status akhir F3–F5

Arah jangka panjang itu sudah tercapai. F3 memindahkan kompilator ke Svara
Core, F4 membuktikan bootstrap deterministik (`gen2 == gen3`), dan F5
mengarsipkan Rust: tidak ada berkas `.rs`, `Cargo.toml`, atau toolchain lain
di HEAD. Emitter ELF kini ditulis oleh kompilator Svara itu sendiri, dan
biner hasil tidak membutuhkan GNU binutils, libc, atau runtime bersama.

Dokumen dan kontrak:

- [docs/native/README.md](docs/native/README.md) — audit, koreksi tahapan,
  gerbang per fase, dan risiko.
- [docs/native/svara-core.md](docs/native/svara-core.md) — spesifikasi tipe,
  memori, syscall, ABI, dan determinisme.
- [docs/native/bootstrap.md](docs/native/bootstrap.md) — prosedur
  gen1/gen2/gen3 dan verifikasi hash.
- [compiler_native/README.md](compiler_native/README.md) — kontrak direktori
  kompilator self-hosted.
- [alat/jalankan.svr](alat/jalankan.svr) — alat bootstrap Svara (bangun,
  uji, pasang, hapus) dari `seed/svarac` tanpa Rust/Cargo.

Sumber Rust lama tetap dapat dibaca di histori Git pada rilis 0.6.0 ke
bawah; ia bukan lagi jalur build.

## Roadmap

- Span posisi untuk galat runtime
- Fungsi variadik dan parameter bernama
- Paket manager dan registry modul
- [selesai] Porting kompilator ke Svara Core dan bootstrap gen1/gen2/gen3
  (F3–F4), beserta arsip Rust (F5)
- [selesai] Pematangan Core 0.7.0: literal teks/karakter/angka, literal
  array, perulangan `untuk`, builtin `cetak`/berkas/`mmap`, dan diagnostik
  galat berposisi
- Dukungan multi-berkas/modul pada driver, lalu pecah `compiler_native/utama.svr`
  menjadi modul
- Optimasi bytecode/VM untuk beban kerja besar
- Routing HTTP deklaratif dan middleware
- Tipe statis opsional di interpreter

## Lisensi

MIT. Lihat [LICENSE](LICENSE).
