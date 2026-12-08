// Lesson system_programming: System Programming
//
// Apa yang dipelajari:
// - std::process::Command untuk menjalankan program lain
// - Membaca environment variable dan argumen proses
// - Operasi filesystem: create, write, read, metadata, permissions
// - Konsep signal handling (dijelaskan tanpa menunggu signal)
//
// Output yang diharapkan: output uname/echo, info environment, file yang
// dibuat lalu dibersihkan; program tidak menunggu input apa pun.

use std::env;
use std::fs;
use std::process::Command;

fn main() {
    println!("=== Command: uname -a ===");
    match Command::new("uname").arg("-a").output() {
        Ok(output) if output.status.success() => {
            let text = String::from_utf8_lossy(&output.stdout);
            println!("  {}", text.trim());
        }
        Ok(output) => println!("  uname keluar dengan status {}", output.status),
        Err(error) => println!("  gagal menjalankan uname: {error}"),
    }

    println!("=== Command: echo ===");
    match Command::new("echo").arg("halo dari proses anak").output() {
        Ok(output) => {
            println!("  status = {}", output.status);
            println!(
                "  stdout = {}",
                String::from_utf8_lossy(&output.stdout).trim()
            );
        }
        Err(error) => println!("  gagal menjalankan echo: {error}"),
    }

    println!("=== environment variable ===");
    match env::var("HOME") {
        Ok(home) => println!("  HOME = {home}"),
        Err(_) => println!("  HOME tidak diset"),
    }
    println!("  jumlah variabel environment = {}", env::vars().count());
    let path_entries = env::var("PATH").map(|p| p.split(':').count()).unwrap_or(0);
    println!("  jumlah entri PATH = {path_entries}");
    println!("  argumen proses = {} item", env::args().count());

    println!("=== filesystem ===");
    let directory = env::temp_dir().join(format!("rust-learning-{}", std::process::id()));
    fs::create_dir_all(&directory).expect("gagal membuat direktori sementara");
    let file_path = directory.join("catatan.txt");

    fs::write(&file_path, "baris pertama\nbaris kedua\n").expect("gagal menulis file");
    println!("  file dibuat: {}", file_path.display());

    let contents = fs::read_to_string(&file_path).expect("gagal membaca file");
    println!("  jumlah baris = {}", contents.lines().count());
    for line in contents.lines() {
        println!("    {line}");
    }

    let metadata = fs::metadata(&file_path).expect("gagal membaca metadata");
    println!("  ukuran = {} byte", metadata.len());
    println!("  readonly awal = {}", metadata.permissions().readonly());

    let mut permissions = metadata.permissions();
    permissions.set_readonly(true);
    fs::set_permissions(&file_path, permissions).expect("gagal mengubah permission");
    let readonly = fs::metadata(&file_path)
        .expect("metadata setelah chmod")
        .permissions()
        .readonly();
    println!("  readonly setelah chmod = {readonly}");

    // Kembalikan permission agar pembersihan tidak terhalang.
    let mut permissions = fs::metadata(&file_path)
        .expect("metadata sebelum restore")
        .permissions();
    permissions.set_readonly(false);
    fs::set_permissions(&file_path, permissions).expect("gagal restore permission");

    fs::remove_file(&file_path).expect("gagal menghapus file");
    fs::remove_dir(&directory).expect("gagal menghapus direktori");
    println!("  cleanup selesai, direktori ada = {}", directory.exists());

    println!("=== signal handling (konsep) ===");
    println!("  SIGINT (Ctrl+C) dan SIGTERM biasanya ditangani dengan");
    println!("  crate `signal-hook` atau `ctrlc`, bukan std saja.");
    println!("  Pola aman: handler hanya set AtomicBool, loop utama berhenti");
    println!("  secara kooperatif. Di sini kita tidak memasang handler dan");
    println!("  tidak menunggu signal, sehingga program langsung selesai.");

    println!("=== catatan proses ===");
    println!("  Command::output menunggu anak selesai dan menangkap stdout/stderr.");
    println!("  Untuk streaming, gunakan spawn + Stdio::piped.");
    println!("=== selesai ===");
}
