// Lesson async_concurrency: Async Concurrency
//
// Apa yang dipelajari:
// - tokio::join! menjalankan beberapa future bersamaan
// - tokio::select! memilih future yang selesai lebih dulu
// - tokio::spawn + mpsc channel untuk komunikasi task
// - tokio::time::timeout untuk membatasi waktu tunggu
//
// Output yang diharapkan: task bersamaan, pemenang select, pesan channel,
// dan timeout tercetak; total < 150 ms tanpa panic.

use std::time::{Duration, Instant};
use tokio::sync::mpsc;
use tokio::time::{sleep, timeout};

async fn task(name: &'static str, millis: u64) -> &'static str {
    sleep(Duration::from_millis(millis)).await;
    name
}

#[tokio::main]
async fn main() {
    println!("=== tokio::join! ===");
    let start = Instant::now();
    let (fast, slow) = tokio::join!(task("cepat", 30), task("lambat", 60));
    println!("  {fast} dan {slow}");
    println!("  selesai dalam {:?} (bukan 90 ms)", start.elapsed());

    println!("=== tokio::select! ===");
    let start = Instant::now();
    tokio::select! {
        winner = task("pemenang", 20) => {
            println!("  {winner} pada {:?}", start.elapsed());
        }
        loser = task("kalah", 80) => {
            println!("  tidak diharapkan: {loser}");
        }
    }
    println!("  future yang kalah dibatalkan saat select selesai.");

    println!("=== spawn + channel ===");
    let (sender, mut receiver) = mpsc::channel::<u32>(4);
    for index in 0..3u32 {
        let sender = sender.clone();
        tokio::spawn(async move {
            sleep(Duration::from_millis(10 * (index as u64 + 1))).await;
            let _ = sender.send(index).await;
        });
    }
    // Clone asli harus di-drop agar receiver tahu pengirim sudah habis.
    drop(sender);

    while let Some(value) = receiver.recv().await {
        println!("  diterima dari task: {value}");
    }

    println!("=== timeout ===");
    let start = Instant::now();
    match timeout(Duration::from_millis(20), task("terlalu lambat", 100)).await {
        Ok(value) => println!("  selesai: {value}"),
        Err(_) => println!("  timeout setelah {:?}, task dibatalkan", start.elapsed()),
    }

    // Timeout yang berhasil.
    match timeout(Duration::from_millis(50), task("masih sempat", 10)).await {
        Ok(value) => println!("  berhasil: {value}"),
        Err(_) => println!("  tidak diharapkan timeout"),
    }

    println!("=== catatan ===");
    println!("  join!   : tunggu semua.");
    println!("  select! : tunggu yang pertama, batalkan sisanya.");
    println!("  timeout : select! implisit antara future dan timer.");
    println!("=== selesai ===");
}
