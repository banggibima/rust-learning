// Lesson async_await: Async/Await
//
// Apa yang dipelajari:
// - async fn, .await, dan async block
// - Menjalankan future tanpa runtime async penuh memakai block_on
// - Kenapa future butuh executor/runtime untuk benar-benar berjalan
// - Perbedaan menjalankan future berurutan vs bersamaan
//
// Output yang diharapkan: nilai-nilai hasil future tercetak berurutan,
// program selesai cepat (< 100 ms) tanpa panic.

use futures::executor::block_on;
use std::time::{Duration, Instant};

// async fn mengembalikan future; body belum dijalankan sampai di-poll.
async fn greet(name: &str) -> String {
    format!("Halo, {name}!")
}

async fn double(value: u64) -> u64 {
    value * 2
}

// Memanggil async fn lain: harus memakai .await.
async fn compute_total(seed: u64) -> u64 {
    let first = double(seed).await;
    let second = double(seed + 1).await;
    first + second
}

// Future yang "tidur" sebentar. Di runtime sungguhan, sleep bersifat async.
// Di sini thread tidur singkat hanya untuk memberi efek waktu yang terlihat.
async fn slow_task(label: &str, millis: u64) -> String {
    std::thread::sleep(Duration::from_millis(millis));
    format!("{label} selesai")
}

fn main() {
    println!("=== async fn + block_on ===");
    let greeting = block_on(greet("Rust"));
    println!("  {greeting}");
    println!("  block_on mem-poll future sampai Ready.");

    println!("=== async block dan async move ===");
    let payload = String::from("data");
    let future = async move {
        // payload dipindahkan ke dalam future.
        format!("{payload} memiliki {} byte", payload.len())
    };
    println!("  {}", block_on(future));

    println!("=== await berurutan ===");
    let start = Instant::now();
    let total = block_on(compute_total(10));
    println!("  total = {total} dalam {:?}", start.elapsed());

    println!("=== futures::join! (mulai bersamaan) ===");
    let start = Instant::now();
    let (left, right) = block_on(async { futures::join!(double(5), double(7)) });
    println!("  hasil = {left} dan {right} dalam {:?}", start.elapsed());
    println!("  join! menunggu keduanya, bukan menjumlahkan secara manual.");

    println!("=== future yang menunggu waktu ===");
    let start = Instant::now();
    let done = block_on(async { slow_task("pekerja", 20).await });
    println!("  {done} setelah {:?}", start.elapsed());
    println!("  Catatan: std::thread::sleep memblokir thread.");
    println!("  Runtime seperti tokio menggantinya dengan timer async");

    println!("=== kenapa butuh runtime ===");
    println!("  1. Future hanya state machine; butuh yang memanggil poll.");
    println!("  2. Saat Pending, executor perlu tahu kapan harus poll lagi");
    println!("     lewat Waker. Tanpa runtime, tidak ada yang mengatur timer/IO.");
    println!("  3. block_on cukup untuk demo, tetapi tidak menjalankan banyak");
    println!("     future secara paralel atau menangani IO jaringan.");

    println!("=== selesai ===");
}
