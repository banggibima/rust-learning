// Lesson tokio_runtime: Tokio Runtime
//
// Apa yang dipelajari:
// - #[tokio::main] dan runtime multi-thread
// - tokio::spawn untuk task konkuren
// - tokio::time::sleep dan join handle
// - tokio::join! untuk menunggu beberapa future
// - Runtime manual lewat Builder di thread terpisah
//
// Output yang diharapkan: beberapa worker selesai dengan waktu yang wajar
// (total < 200 ms), semua task di-join, tanpa panic.

use std::time::{Duration, Instant};
use tokio::time::sleep;

async fn worker(id: u32, millis: u64) -> String {
    sleep(Duration::from_millis(millis)).await;
    format!("worker-{id} selesai setelah {millis} ms")
}

#[tokio::main]
async fn main() {
    println!("=== #[tokio::main] ===");
    println!("  runtime aktif, main adalah async fn");
    println!(
        "  parallelism mesin ini: {:?}",
        std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(1)
    );

    println!("=== spawn task ===");
    let start = Instant::now();
    let first = tokio::spawn(worker(1, 30));
    let second = tokio::spawn(worker(2, 60));

    let (result_a, result_b) = tokio::join!(first, second);
    println!("  {}", result_a.unwrap());
    println!("  {}", result_b.unwrap());
    println!("  total waktu spawn: {:?}", start.elapsed());

    println!("=== tokio::join! pada future biasa ===");
    let start = Instant::now();
    let (left, right) = tokio::join!(worker(3, 20), worker(4, 40));
    println!("  {left}");
    println!("  {right}");
    println!("  total waktu join: {:?}", start.elapsed());

    println!("=== sequential vs concurrent ===");
    let start = Instant::now();
    let _ = worker(5, 20).await;
    let _ = worker(6, 20).await;
    println!("  sequential: {:?}", start.elapsed());

    let start = Instant::now();
    let _ = tokio::join!(worker(5, 20), worker(6, 20));
    println!("  concurrent: {:?}", start.elapsed());

    println!("=== runtime manual di thread terpisah ===");
    let handle = std::thread::spawn(|| {
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
            .expect("gagal membuat runtime");

        runtime.block_on(async {
            sleep(Duration::from_millis(10)).await;
            let value = tokio::spawn(async { 21 * 2 }).await.unwrap();
            value
        })
    });

    let manual = handle.join().expect("thread runtime panic");
    println!("  hasil runtime manual: {manual}");

    println!("=== selesai ===");
    println!("  Semua task sudah di-join; tidak ada yang menunggu selamanya.");
}
