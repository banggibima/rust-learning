// Lesson threads: Banyak Thread, thread::scope, join, dan Data Bersama
//
// Apa yang dipelajari:
// - Menjalankan beberapa thread dan mengumpulkan hasilnya lewat `join`
// - `std::thread::scope` untuk meminjam data lokal tanpa `Arc`
// - Membagi slice menjadi beberapa bagian untuk diproses paralel
// - Menulis ke state bersama dengan `Mutex` di dalam scope
//
// Output yang diharapkan:
// - Hasil kali tiap worker dan totalnya
// - Jumlah elemen yang diproses per thread
// - Total penjumlahan slice yang diproses paralel lewat scope
// - Penghitung bersama yang diisi scoped thread

use std::sync::Mutex;
use std::thread;

fn main() {
    println!("=== informasi runtime thread ===");
    let paralel = thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(1);
    println!("  thread logis tersedia: {paralel}");
    println!(
        "  thread utama: {:?}",
        thread::current().name().unwrap_or("main")
    );

    println!("=== beberapa thread dengan join ===");
    let handles: Vec<_> = (1..=4)
        .map(|worker| {
            thread::spawn(move || {
                let hasil = worker * 10;
                (worker, hasil)
            })
        })
        .collect();

    let mut total = 0;
    for handle in handles {
        let (worker, hasil) = handle.join().expect("thread tidak panik");
        println!("  worker {worker}: {hasil}");
        total += hasil;
    }
    println!("  total: {total}");

    println!("=== thread::scope meminjam data lokal ===");
    let data: Vec<u64> = (1..=8).collect();
    let (kiri, kanan) = data.split_at(4);

    let jumlah = thread::scope(|scope| {
        let handle_kiri = scope.spawn(|| kiri.iter().sum::<u64>());
        let handle_kanan = scope.spawn(|| kanan.iter().sum::<u64>());
        handle_kiri.join().unwrap() + handle_kanan.join().unwrap()
    });
    println!("  data: {data:?}");
    println!("  bagian kiri  : {kiri:?}");
    println!("  bagian kanan : {kanan:?}");
    println!("  total dari scope: {jumlah}");

    println!("=== scope menulis ke Mutex bersama ===");
    let counter = Mutex::new(0);
    thread::scope(|scope| {
        for chunk in data.chunks(2) {
            let counter = &counter;
            scope.spawn(move || {
                let subtotal: u64 = chunk.iter().sum();
                *counter.lock().unwrap() += subtotal;
            });
        }
    });
    for chunk in data.chunks(2) {
        println!(
            "  chunk {chunk:?} -> subtotal {}",
            chunk.iter().sum::<u64>()
        );
    }
    println!("  counter setelah scope: {}", *counter.lock().unwrap());

    println!("=== join mengembalikan Result ===");
    let gagal = thread::spawn(|| {
        // thread ini selesai normal; Result tetap Ok
        21
    });
    match gagal.join() {
        Ok(nilai) => println!("  thread selesai dengan nilai {nilai}"),
        Err(_) => println!("  thread panik"),
    }
    println!("  total data: {}", data.iter().sum::<u64>());
}
