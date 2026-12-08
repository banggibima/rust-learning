# Rust Learning

Struktur latihan Rust dari beginner sampai advanced. Semua lesson adalah crate
binary di dalam satu Cargo workspace, jadi tetap ada satu `Cargo.toml` dan satu
`Cargo.lock` di root.

## Struktur

```
rust-learning/
├── beginner/       18 crate
├── intermediate/   18 crate
├── advanced/       18 crate
├── README.md
├── Cargo.toml      (workspace)
└── Cargo.lock
```

Setiap folder lesson berisi `Cargo.toml` dan `src/main.rs`, dan sudah diisi
contoh nyata untuk topiknya (bukan placeholder). Bagian atas `src/main.rs`
menjelaskan apa yang dipelajari beserta output yang diharapkan.

## Requirements

- Rust stable (edition 2024)
- Cargo 1.85+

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
```

`cargo run` tanpa `-p` akan menjalankan `beginner/01_hello_world`
(`default-members`).

## Menambah dependency

Tambahkan di `Cargo.toml` crate lesson yang bersangkutan, bukan di root:

```toml
[dependencies]
tokio = { version = "1", features = ["full"] }
```

## Catatan

- Folder `projects/` belum disertakan.