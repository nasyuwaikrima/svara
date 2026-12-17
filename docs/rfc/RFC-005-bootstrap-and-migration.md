# RFC-005 — Bootstrap & Migration

| Bidang | Isi |
|---|---|
| RFC | 005 |
| Judul | Bootstrap & Migration |
| Status | **Sebagian diimplementasikan: migrasi 0.8.0 dan rotasi seed selesai; detail proposal tetap draft** |
| Penulis | Tim desain Svara (draf AI-assisted untuk review) |
| Tanggal draf | 2026-12-16 |
| Bergantung pada | RFC-001, RFC-002, RFC-003, RFC-004 |
| Mempengaruhi | Implementasi compiler, seed rotation, CI, docs, tests, tooling |

> **Catatan implementasi 0.10.0:** jalur migrasi sintaks dan rotasi seed sudah dieksekusi untuk irisan 0.8.0, 0.9.0, dan 0.10.0, termasuk bootstrap sumber kompilator modular lewat driver multi-berkas (lihat [bootstrap.md](../../native/bootstrap.md) §7); sisa rencana bootstrap tetap proposal dan aturan determinisme/fixpoint tetap berlaku.

## 1. Ringkasan

RFC ini mendefinisikan jalur bootstrap untuk perubahan breaking Svara 0.8 dengan invarian:

- self-hosting tetap terjaga;
- `sha256(gen2)==sha256(gen3)` tetap menjadi gate;
- seed diverifikasi;
- build utama tetap tanpa toolchain bahasa luar.

Karena seed lama tidak memahami sintaks baru, migrasi butuh **artefak transisi mekanis**.

## 2. Masalah

Keadaan saat ini:
- `seed/svarac` (lama) hanya mengerti sintaks Core lama (`fungsi/variabel/kembali/...`).
- Compiler baru akan ditulis dalam sintaks baru (`fn/var/return/...`) dan semantik baru.
- Semua source Svara di repo (compiler, alat, tes) juga harus bermigrasi.

Tanpa strategi transisi, self-hosting putus.

## 3. Opsi transisi

### Opsi A — Source-to-source translator mekanis (rekomendasi default)

Alur:
1. Tulis **translator** dalam sintaks lama (bisa dikompilasi `seed/svarac`).
2. `seed/svarac` mengompilasi translator -> `translator-bin`.
3. `translator-bin` mengubah source baru (sintaks baru) menjadi source lama-semantik-setara (atau IR/source yang bisa diterima bridge) **atau** langsung menghasilkan compiler bridge. (perlu dipilih bentuknya)
4. Jalur lebih praktis:

**A1 (translator source->source):**
- `seed` build `translator-old` (ditulis sintaks lama).
- `translator-old` menerjemahkan `compiler_new.svr` (sintaks baru) -> `compiler_new_as_old.svr` (sintaks lama sementara).
- `seed` compile `compiler_new_as_old.svr` -> `gen1`.
- `gen1` compile `compiler_new.svr` (sintaks baru) -> `gen2`.
- `gen2` compile `compiler_new.svr` -> `gen3`.
- verifikasi `sha256(gen2)==sha256(gen3)`.
- rotasi seed ke `gen2` (terkontrol).

Kelebihan: seed lama tetap dipakai; translator sederhana bisa diverifikasi.
Kekurangan: butuh subset sintaks baru yang bisa dipetakan mekanis ke sintaks lama.

### Opsi B — Compiler bridge dual-frontend sementara

Compiler bridge (ditulis sintaks lama) menerima sintaks lama+baru.
Kelebihan: tidak butuh source terjemahan terpisah.
Kekurangan: kompleksitas parser meningkat; risiko bug mode ganda; lebih sulit dibuktikan.

### Opsi C — Re-bootstrap lewat seed baru manual (ditolak)

Membuat seed baru di luar proses terverifikasi. Ditolak: merusak rantai kepercayaan.

## 4. Rekomendasi

Pilih **Opsi A1** sebagai default, dengan syarat:
- subset sintaks baru 0.8 dipilih agar bisa dipetakan mekanis dari/ke bentuk yang dipahami seed lama selama fase transisi;
- translator kecil, deterministik, diuji;
- translator juga punya jalur verifikasi.

Jika A1 tidak mungkin untuk fitur tertentu, evaluasi B secara terbatas dan eksplisit.

**OQ-MIG1:** Bentuk translator: source-to-source atau source-to-AST-binary?
**OQ-MIG2:** Apakah translator hanya dipakai sekali untuk rotasi seed, atau disimpan sebagai alat arsip?

## 5. Prosedur bootstrap target (proposal)

### Fase 0 — Persiapan (desain)
- RFC-001..004 disetujui.
- Peta migrasi sintaks lengkap.
- Test migration plan disiapkan.

### Fase 1 — Implementasi translator (sintaks lama)
- `tools/translator.svr` (nama ilustratif) ditulis dengan sintaks lama.
- Dibangun dengan `seed/svarac`.
- Diuji pada fixture kecil (golden tests).

### Fase 2 — Port compiler ke sintaks baru (source)
- `compiler_native/` (`utama.svr` + `modul/*.svr`, modular sejak 0.10.0) ditulis ulang ke sintaks baru (di branch kerja desain/implementasi).
- `alat/jalankan.svr` ikut ditulis ulang.
- Tests native ikut dimigrasikan.

### Fase 3 — Bootstrap silang
```text
seed/svarac + translator-old -> translator-bin
translator-bin compiler_new.svr -> compiler_bridge_input.svr  (jika perlu)
seed/svarac compile compiler_bridge_input.svr -o gen1
gen1 compile compiler_new.svr -o gen2
gen2 compile compiler_new.svr -o gen3
sha256(gen2) == sha256(gen3)
```

### Fase 4 — Rotasi seed
- Verifikasi gen2/gen3 fixpoint.
- Verifikasi corpus penuh pada gen2/gen3.
- Ganti `seed/svarac` dengan gen2 terverifikasi.
- Perbarui hash seed tercatat di alat.
- Commit terkontrol: “rotate seed for 0.8 syntax bootstrap”.

### Fase 5 — Pembersihan
- Hapus jalur transisi sementara jika tidak diperlukan.
- Simpan translator sebagai arsip bila berguna untuk audit.

## 6. Gate verifikasi

| Gate | Wajib |
|---|---:|
| Translator dibangun dari seed lama | Ya |
| Translator deterministik | Ya |
| gen2 == gen3 | Ya |
| Corpus lama yang dimigrasi lulus | Ya |
| Corpus negatif lulus | Ya |
| Hash seed baru tercatat | Ya |
| CI hijau (tanpa toolchain luar) | Ya |
| Docs/migration guide diperbarui | Ya |

## 7. Rencana migrasi artefak

| Artefak | Aksi |
|---|---|
| `compiler_native/` (`utama.svr` + `modul/*.svr`) | Migrasi sintaks/semantik ke 0.8; modular sejak 0.10.0 |
| `alat/jalankan.svr` | Migrasi; tetap verifikasi seed hash + fixpoint |
| `tests/native/*.svr` | Migrasi sintaks; pertahankan maksud test; tambah test baru |
| `examples/*` | Pisahkan arsip lama; buat contoh 0.8 baru |
| `docs/*` | Update spec; tandai arsip lama |
| `README.md` | Jadikan Svara 0.8/Core baru sebagai HEAD; arsip 0.6.0/0.7.0 lama jelas |
| `CHANGELOG.md` | Catat breaking change + migration |
| `seed/svarac` | Rotasi hanya setelah gate |

## 8. Risiko

| Risiko | Mitigasi |
|---|---|
| Translator bug menyisipkan semantik salah | Golden tests; diff output; bootstrap fixpoint |
| Mapping sintaks tidak 1:1 | Batasi subset 0.8 fase transisi; ubah desain sintaks |
| Seed rotasi prematur | Gate fixpoint + corpus + review hash |
| Migrasi test mengubah makna | Simpan peta old->new per test |
| Compiler jadi terlalu besar | Cut-list 0.8, no generics/ownership |

## 9. Strategi migrasi source (mekanis)

Pemetaan minimal (RFC-004):

- `fungsi` -> `fn`
- `variabel` -> `var`
- `tetap` -> `let`/`const` (sesuai keputusan)
- `kembali` -> `return`
- `jika/selainnya` -> `if/else`
- `selama` -> `while`
- `untuk` -> `for`/`while`
- `benar/salah/kosong` -> `true/false/null`
- tipe `i64/u8/bool` tetap; `*u8` perlu review manual/aturan kontekstual
- tambah `;` sesuai grammar

Translator harus melaporkan konstruksi yang tidak bisa dipetakan aman.

## 10. Kriteria penerimaan RFC-005

- Ada opsi transisi terpilih (A1/B) dengan justifikasi.
- Ada jalur end-to-end seed->translator->gen1->gen2->gen3.
- Ada prosedur rotasi seed.
- Ada rencana migrasi semua artefak.
- Ada gate determinisme/fixpoint.

## 11. Open Questions

- OQ-MIG1 Bentuk translator (source-to-source vs lainnya).
- OQ-MIG2 Translator disimpan permanen atau sementara.
- OQ-MIG3 Apakah compiler bridge dual-parse dipakai sebagai fallback.
- OQ-MIG4 Bagaimana memetakan string `*u8` lama ke `str/[]u8/*const u8` baru secara mekanis.
- OQ-MIG5 Urutan migrasi: compiler dulu atau tests+alat dulu.

*Dokumen ini adalah proposal desain; status implementasi 0.10.0 dicatat di [svara-core.md](../../native/svara-core.md).*
