# RFC-010 — Installation & Distribution

| Bidang | Isi |
|---|---|
| RFC | 010 |
| Judul | Installation & Distribution |
| Status | **Tooling instalasi diimplementasikan; roadmap distribusi masih proposal** |
| Penulis | Tim desain Svara (draf AI-assisted untuk review) |
| Tanggal draf | 2026-12-16 |
| Bergantung pada | RFC-001, RFC-005 |
| Mempengaruhi | README, `install.sh`, `alat/jalankan.svr`, CI, docs |

> **Batas:** RFC ini tidak mengubah compiler, grammar, lexer, seed, atau semantik bahasa. Tooling instalasi (`install.sh`, `docs/install.md`) sudah diimplementasikan; roadmap distribusi lanjutan di bawah masih proposal.

## 1. Ringkasan

Svara harus bisa dipasang semudah bahasa besar: satu perintah, per-user,
tanpa `sudo`, dengan verifikasi bootstrap dan uninstall yang jelas.

## 2. Tujuan

- Instalasi satu perintah dari repo (`./install.sh`).
- Instalasi remote (`curl | sh`) yang mengambil source dan membangun dari seed.
- Default per-user (`$HOME/.local/bin`), prefix dapat dikonfigurasi.
- Verifikasi fixpoint `sha256(gen2)==sha256(gen3)` sebelum pasang.
- Perintah `svara` yang familier (`init`, `build`, `run`, `check`, `version`).
- Uninstall bersih.

## 3. Non-goal (0.7/0.8)

- Package manager/dependency resolver.
- Auto-update.
- Instalasi Windows/macOS.
- Biner prakompilasi untuk semua distro.
- Signature kriptografis release (direncanakan, belum).

## 4. Komponen

| Komponen | Peran |
|---|---|
| `install.sh` | Bootstrap installer (satu-satunya shell yang diizinkan) |
| `alat/jalankan.svr` | Build/uji/pasang native (Svara) |
| `seed/svarac` | Trust anchor bootstrap |
| `$PREFIX/bin/svarac` | Compiler terpasang |
| `$PREFIX/bin/svara` | Wrapper CLI (dihasilkan installer) |

## 5. Alur installer

```text
install.sh
  -> cari repo (lokal atau clone)
  -> seed/svarac -> jalankan
  -> jalankan bangun   (gen2/gen3 + fixpoint)
  -> jalankan uji      (opsional)
  -> jalankan pasang $PREFIX/bin
  -> tulis wrapper svara
  -> verifikasi + smoke test
  -> PATH guidance
```

## 6. Keamanan/trust

- Seed hash diverifikasi oleh `alat/jalankan.svr`.
- Fixpoint gen2==gen3 adalah gate instalasi.
- Mode remote memakai `git` branch/tag; commit dapat diaudit.
- Tidak ada `sudo` default.
- Tidak ada download biner compiler dari jaringan; yang diambil adalah source.

## 7. Pengecualian CI

Repo menolak `.sh` selain `install.sh`. Alasannya: installer adalah
bootstrap/distribusi, bukan implementasi bahasa. Aturan ini harus tetap
sempit: jangan menambah skrip shell lain tanpa RFC.

## 8. Roadmap distribusi

| Fase | Isi |
|---|---|
| Sekarang | `install.sh` lokal/remote, pasang per-user |
| Berikutnya | Release tarball + `SHA256SUMS` + verifikasi checksum |
| Nanti | Signature release, package manager, version manager |
| Jangka panjang | Paket distro (deb/rpm/apk), Windows/macOS |

## 9. Open Questions

- OQ-INST1 Format release: tarball source vs biner per-target.
- OQ-INST2 Checksum/signature release.
- OQ-INST3 Version manager (`svaraup`?) dan multi-versi.
- OQ-INST4 Dukungan shell completion.
- OQ-INST5 Kebijakan update/rollback.
