// Lesson concurrency: thread::spawn, move, join, Channel, dan Arc<Mutex>
//
// Apa yang dipelajari:
// - Membuat thread dengan `thread::spawn` dan menunggu hasil dengan `join`
// - Kata kunci `move` agar data berpindah kepemilikan ke dalam thread
// - Message passing dengan `mpsc::channel` dan banyak pengirim
// - State bersama antar thread memakai `Arc<Mutex<T>>`
//
// Output yang diharapkan:
// - Hasil perhitungan dari thread utama dan thread tambahan
// - Pesan-pesan dari beberapa worker dalam urutan yang sudah diurutkan
// - Penghitung akhir yang konsisten dari banyak thread

use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    println!("=== thread::spawn dan join ===");
    let handle = thread::spawn(|| 6 * 7);
    println!("  hasil thread: {}", handle.join().unwrap());

    println!("=== move memindahkan kepemilikan ===");
    let pesan = String::from("data untuk thread");
    let handle = thread::spawn(move || pesan.len());
    println!("  panjang pesan di thread: {}", handle.join().unwrap());

    println!("=== banyak thread sekaligus ===");
    let handles: Vec<_> = (1..=4).map(|id| thread::spawn(move || id * id)).collect();
    let hasil: Vec<i32> = handles.into_iter().map(|h| h.join().unwrap()).collect();
    println!("  kuadrat 1..=4: {hasil:?}");
    println!("  jumlah: {}", hasil.iter().sum::<i32>());

    println!("=== message passing dengan channel ===");
    let (tx, rx) = mpsc::channel();
    for worker in 1..=3 {
        let pengirim = tx.clone();
        thread::spawn(move || {
            pengirim
                .send(format!("worker {worker} selesai"))
                .expect("receiver masih hidup");
        });
    }
    // Pengirim asli harus di-drop agar `for msg in rx` berhenti.
    drop(tx);

    let mut terkumpul = Vec::new();
    for pesan in rx {
        terkumpul.push(pesan);
    }
    terkumpul.sort();
    for pesan in &terkumpul {
        println!("  diterima: {pesan}");
    }
    println!("  total pesan: {}", terkumpul.len());

    println!("=== state bersama dengan Arc<Mutex<T>> ===");
    let counter = Arc::new(Mutex::new(0));
    let mut handles = Vec::new();
    for _ in 0..4 {
        let shared = Arc::clone(&counter);
        handles.push(thread::spawn(move || {
            for _ in 0..250 {
                let mut nilai = shared.lock().unwrap();
                *nilai += 1;
            }
        }));
    }
    for handle in handles {
        handle.join().unwrap();
    }
    println!("  counter akhir: {}", *counter.lock().unwrap());
    println!("  diharapkan 1000 dari 4 thread x 250 increment");

    println!("=== ringkasan ===");
    println!("  channel cocok untuk mengirim pesan, Mutex untuk berbagi state");
    println!("  Arc membuat banyak thread bisa memiliki Mutex yang sama");
}
