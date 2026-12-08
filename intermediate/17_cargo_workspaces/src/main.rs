// Lesson cargo_workspaces: Workspace, env! Metadata, dan Struktur Root
//
// Apa yang dipelajari:
// - Cara satu workspace menampung banyak crate sekaligus
// - Variabel `env!` yang diisi Cargo saat kompilasi
// - Menemukan root workspace dengan menelusuri direktori induk
// - Membaca daftar member dan menghitung crate per level
//
// Output yang diharapkan:
// - Nama paket, versi, dan direktori manifest crate ini
// - Lokasi root workspace beserta baris `members`/`resolver`
// - Posisi crate ini relatif terhadap root
// - Jumlah crate pada level beginner, intermediate, dan advanced

use std::env;
use std::fs;
use std::path::{Path, PathBuf};

/// Menelusuri ke atas sampai menemukan Cargo.toml yang punya bagian `[workspace]`.
fn find_workspace_root(start: &Path) -> Option<PathBuf> {
    let mut current = Some(start);
    while let Some(dir) = current {
        let manifest = dir.join("Cargo.toml");
        if let Ok(contents) = fs::read_to_string(&manifest) {
            if contents.lines().any(|line| line.trim() == "[workspace]") {
                return Some(dir.to_path_buf());
            }
        }
        current = dir.parent();
    }
    None
}

/// Menghitung subfolder yang memiliki Cargo.toml sendiri.
fn count_crates(level: &Path) -> usize {
    let Ok(entries) = fs::read_dir(level) else {
        return 0;
    };
    entries
        .filter_map(|entry| entry.ok())
        .filter(|entry| entry.path().join("Cargo.toml").is_file())
        .count()
}

fn main() {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));

    println!("=== Metadata crate (diisi Cargo saat kompilasi) ===");
    println!("  CARGO_PKG_NAME     : {}", env!("CARGO_PKG_NAME"));
    println!("  CARGO_PKG_VERSION  : {}", env!("CARGO_PKG_VERSION"));
    println!("  CARGO_MANIFEST_DIR : {}", manifest_dir.display());
    println!(
        "  deskripsi opsional  : {}",
        option_env!("CARGO_PKG_DESCRIPTION")
            .filter(|teks| !teks.is_empty())
            .unwrap_or("(tidak diisi)")
    );

    match find_workspace_root(&manifest_dir) {
        Some(root) => {
            println!("=== Root workspace ditemukan ===");
            println!("  root path : {}", root.display());

            let relatif = manifest_dir.strip_prefix(&root).unwrap_or(&manifest_dir);
            println!("  crate ini : {}", relatif.display());

            let manifest = fs::read_to_string(root.join("Cargo.toml")).unwrap_or_default();
            println!("=== Baris penting Cargo.toml root ===");
            for line in manifest.lines() {
                let trimmed = line.trim();
                if trimmed.starts_with("members")
                    || trimmed.starts_with("default-members")
                    || trimmed.starts_with("resolver")
                {
                    println!("  {trimmed}");
                }
            }

            println!("=== Jumlah crate per level ===");
            let mut total = 0;
            for level in ["beginner", "intermediate", "advanced"] {
                let jumlah = count_crates(&root.join(level));
                total += jumlah;
                println!("  {level:13}: {jumlah} crate");
            }
            println!("  {:<13}: {total} crate", "total");

            let punya_lock = root.join("Cargo.lock").is_file();
            let target = root.join("target");
            println!("=== Berkas bersama ===");
            println!("  Cargo.lock ada? {}", punya_lock);
            println!("  folder target : {}", target.display());
            println!("  satu workspace berbagi satu Cargo.lock dan satu folder target");
        }
        None => println!("crate ini berdiri sendiri, tidak menemukan root workspace"),
    }

    println!("=== Konteks saat dijalankan ===");
    println!(
        "  current dir : {}",
        env::current_dir()
            .map(|path| path.display().to_string())
            .unwrap_or_else(|_| String::from("tidak diketahui"))
    );
    println!(
        "  executable  : {}",
        env::current_exe()
            .map(|path| path.display().to_string())
            .unwrap_or_else(|_| String::from("tidak diketahui"))
    );
    println!(
        "  argumen extra: {}",
        env::args().skip(1).collect::<Vec<_>>().len()
    );

    println!("=== Cara kerja workspace ===");
    println!("  1. root Cargo.toml hanya berisi [workspace] dan daftar members");
    println!("  2. setiap member punya [package] serta Cargo.toml sendiri");
    println!("  3. satu Cargo.lock dan satu folder target dipakai bersama");
    println!("  4. pilih crate dengan `cargo run -p <nama-paket>`");
    println!("  5. perintah dari root berlaku untuk semua member bila memakai --workspace");
}
