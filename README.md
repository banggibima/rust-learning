# Rust Learning

[![CI](https://github.com/banggibima/rust-learning/actions/workflows/ci.yml/badge.svg)](https://github.com/banggibima/rust-learning/actions/workflows/ci.yml)

Struktur latihan Rust dari beginner sampai advanced. Semua lesson adalah crate
binary di dalam satu Cargo workspace, jadi tetap ada satu `Cargo.toml` dan satu
`Cargo.lock` di root.

## Struktur

```
rust-learning/
├── beginner/       18 crate lesson
├── intermediate/   18 crate lesson
├── advanced/       18 crate lesson
│   └── 13_procedural_macros/
│       └── derive_macros/   crate proc-macro (pendukung lesson 13)
├── .github/workflows/ci.yml
├── rust-toolchain.toml
├── README.md
├── Cargo.toml      (workspace)
└── Cargo.lock
```

Setiap folder lesson berisi `Cargo.toml` dan `src/main.rs`, dan sudah diisi
contoh nyata untuk topiknya (bukan placeholder). Bagian atas `src/main.rs`
menjelaskan apa yang dipelajari beserta output yang diharapkan.

Satu-satunya crate non-lesson adalah `derive_macros` di
`advanced/13_procedural_macros`. Proc-macro wajib berupa crate library
terpisah dengan `proc-macro = true`, jadi lesson tersebut memakainya lewat
dependency `path`. Total ada 55 package di workspace.

## Requirements

- Rust stable (edition 2024)
- Cargo 1.85+

`rust-toolchain.toml` menyematkan channel `stable` beserta komponen `rustfmt`
dan `clippy`, sehingga toolchain lokal sama dengan yang dipakai CI.

## Menjalankan lesson

```bash
# lihat semua crate di workspace
cargo metadata --no-deps --format-version 1 | jq -r '.packages[].name'

# jalankan satu lesson (format: lesson_<level>_<nama>)
cargo run -p lesson_beginner_01_hello_world

# compile semuanya
cargo build --workspace

# jalankan semua test (lesson testing ada di intermediate/14)
cargo test --workspace

# cek format dan lint (dipakai CI)
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
```

`cargo run` tanpa `-p` akan menjalankan `beginner/01_hello_world`
(`default-members`).

## Menambah dependency

Tambahkan di `Cargo.toml` crate lesson yang bersangkutan, bukan di root:

```toml
[dependencies]
tokio = { version = "1", features = ["full"] }
```

## Catatan portabilitas

Lesson yang menyentuh platform tertentu tetap bisa dikompilasi di semua OS:

- `advanced/15_ffi` memanggil libc hanya di Unix (`#[cfg(unix)]`) dan memakai
  padanan Rust murni di platform lain.
- `advanced/18_system_programming` menyiapkan `uname`, `HOME`/`USERPROFILE`,
  dan pemisah `PATH` agar sesuai platform.

## Roadmap

- Folder `projects/` (proyek gabungan semua konsep) belum dibuat.
- CI baru berjalan di Ubuntu; matriks macOS/Windows menyusul bila diperlukan.
