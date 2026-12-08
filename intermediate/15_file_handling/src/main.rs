// Lesson file_handling: std::fs, BufReader, BufWriter, Path, dan Cleanup
//
// Apa yang dipelajari:
// - Menulis dan membaca berkas dengan `std::fs`
// - Buffered I/O memakai `BufWriter` dan `BufReader`
// - Mengolah `Path`/`PathBuf`: nama, ekstensi, dan direktori induk
// - Membuat direktori sementara yang unik lalu membersihkannya
//
// Output yang diharapkan:
// - Bukti berkas berhasil ditulis dan dibaca kembali baris per baris
// - Informasi path: nama berkas, ekstensi, dan induk direktori
// - Jumlah baris serta ukuran berkas
// - Pesan bahwa direktori sementara sudah dibersihkan

use std::fs::{self, File};
use std::io::{self, BufRead, BufReader, BufWriter, Write};
use std::path::Path;

fn run() -> io::Result<()> {
    let base = std::env::temp_dir().join(format!("rust_lesson_15_{}", std::process::id()));
    fs::create_dir_all(&base)?;
    println!("=== Direktori sementara ===");
    println!("  direktori dibuat: {}", base.is_dir());

    let file_path = base.join("catatan.txt");

    println!("=== Menulis dengan BufWriter ===");
    {
        let file = File::create(&file_path)?;
        let mut writer = BufWriter::new(file);
        writeln!(writer, "baris pertama: generics")?;
        writeln!(writer, "baris kedua: traits")?;
        writeln!(writer, "baris ketiga: lifetimes")?;
        writer.flush()?;
    }
    println!("  berkas dibuat: {}", file_path.exists());

    println!("=== Menambahkan satu baris (append) ===");
    {
        let file = fs::OpenOptions::new().append(true).open(&file_path)?;
        let mut writer = BufWriter::new(file);
        writeln!(writer, "baris keempat: concurrency")?;
    }

    println!("=== Membaca dengan BufReader ===");
    let file = File::open(&file_path)?;
    let reader = BufReader::new(file);
    let mut jumlah_baris = 0;
    for (index, baris) in reader.lines().enumerate() {
        println!("  {}: {}", index + 1, baris?);
        jumlah_baris += 1;
    }
    println!("  total baris: {jumlah_baris}");

    println!("=== Metadata berkas ===");
    let metadata = fs::metadata(&file_path)?;
    println!("  ukuran: {} byte", metadata.len());
    println!("  ini berkas? {}", metadata.is_file());

    println!("=== Operasi Path ===");
    print_path_info(&file_path, &base);

    println!("=== Isi direktori ===");
    let mut entries: Vec<String> = fs::read_dir(&base)?
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    entries.sort();
    for entry in &entries {
        println!("  - {entry}");
    }

    println!("=== Membaca seluruh isi sekaligus ===");
    let isi = fs::read_to_string(&file_path)?;
    println!("  jumlah karakter: {}", isi.chars().count());
    println!("  diawali dengan: {}", isi.lines().next().unwrap_or(""));

    println!("=== Cleanup ===");
    fs::remove_file(&file_path)?;
    fs::remove_dir_all(&base)?;
    println!("  berkas dihapus: {}", !file_path.exists());
    println!("  direktori dihapus: {}", !base.exists());
    Ok(())
}

fn print_path_info(path: &Path, base: &Path) {
    let relatif = path.strip_prefix(base).unwrap_or(path);
    println!("  relatif ke dir sementara: {}", relatif.display());
    println!(
        "  nama      : {}",
        path.file_name().unwrap_or_default().to_string_lossy()
    );
    println!(
        "  ekstensi  : {}",
        path.extension().unwrap_or_default().to_string_lossy()
    );
    println!("  induk == dir sementara? {}", path.parent() == Some(base));
    println!("  absolut?  : {}", path.is_absolute());
}

fn main() {
    if let Err(error) = run() {
        eprintln!("operasi berkas gagal: {error}");
    } else {
        println!("semua operasi berkas selesai tanpa error");
    }
}
