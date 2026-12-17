# Omniflow

Fullstack Dioxus 0.7: satu basis kode untuk Web, Android, iOS, Windows, macOS,
dan Linux, dengan backend Rust (Axum) di proyek yang sama.

Fitur awal: daftar/masuk (modul `identity`) dan alur kerja berisi langkah
berurutan (modul `workflow`).

## Arsitektur

Modular monolith; tiap modul memakai Clean/Hexagonal Architecture dengan model DDD.

```
apps/omniflow                  entry point + composition root (memilih adapter)
crates/
  ui/                          komponen Dioxus (semua platform)
  api/                         adapter masuk: server function, sesi, peta error
  contracts/                   DTO antara client dan server
  shared/kernel/               UserId, RuleViolation, Clock
  modules/<nama>/
    domain/                    aturan bisnis murni, tanpa I/O
    application/               use case + port (trait)
    infrastructure/            adapter keluar: memory, PostgreSQL, Argon2
```

Arah dependensi: `ui → api → application → domain`, dan
`infrastructure → application`. Karena tiap lapisan adalah crate terpisah,
pelanggaran arah langsung gagal compile.

Aturan modul:

- Modul tidak saling bergantung. Yang boleh dibagi hanya isi `shared/kernel`.
- Tabel diawali nama modul, tanpa foreign key lintas modul.
- DTO dipetakan di `api`; tipe domain tidak dikirim ke client.

### Menambah modul

1. Buat `crates/modules/<nama>/{domain,application,infrastructure}`.
2. Daftarkan di `Cargo.toml` root.
3. Tambah DTO di `contracts`, server function di `api`, halaman di `ui`.
4. Rangkai service di `apps/omniflow/src/bootstrap.rs`.

### Mengganti database atau penyedia

Implementasikan port di `application/src/ports.rs` (atau trait repository) lalu
pasang di `bootstrap.rs`. Domain dan use case tidak berubah.

## Persiapan

- Rust stable lewat [rustup](https://rustup.rs)
- `rustup target add wasm32-unknown-unknown`
- `cargo install dioxus-cli --version 0.7.10 --locked`

## Menjalankan

```sh
cp .env.example .env
docker compose up -d        # opsional; tanpa DATABASE_URL data disimpan di memori
```

`.env` dibaca dari folder kerja atau induknya. Semua perintah `dx` dijalankan
dari `apps/omniflow`:

| Target | Perintah |
| --- | --- |
| Web + server | `dx serve --platform web` |
| Desktop (macOS/Windows/Linux) | `dx serve --platform desktop` |
| iOS simulator | `dx serve --platform ios` |
| Android | `dx serve --platform android` |

Tanpa `.env`/`COOKIE_SECURE=false`, build release mengirim cookie `Secure`
sehingga login hanya berjalan lewat HTTPS.

### Client native dan alamat server

Alamat server ditanam saat build:

```sh
OMNIFLOW_SERVER_URL=https://api.contoh.com dx build --platform android --release
```

Tanpa itu dipakai `http://127.0.0.1:8080`. Pada perangkat atau emulator Android,
jalankan `adb reverse tcp:8080 tcp:8080`.

Toolchain tambahan: Android butuh SDK + NDK (`ANDROID_HOME`,
`ANDROID_NDK_HOME`) dan target `aarch64-linux-android`; iOS butuh Xcode dan
target `aarch64-apple-ios-sim`; desktop Linux butuh paket WebKitGTK (lihat
`.github/workflows/ci.yml`). Build desktop dilakukan di OS tujuannya.

## Tes

Tidak butuh database atau server:

```sh
cargo test -p identity-domain -p identity-application \
           -p workflow-domain -p workflow-application
```

## Belum dikerjakan

- Sesi di desktop/mobile hanya disimpan di memori: setelah aplikasi ditutup
  pengguna harus masuk lagi. Perlu penyimpanan aman per platform.
- Belum ada rate limit untuk login dan pendaftaran.
- Sesi kedaluwarsa baru dihapus saat dipakai lagi.
- Daftar alur belum dipaginasi.
