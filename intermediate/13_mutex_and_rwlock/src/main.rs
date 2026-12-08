// Lesson mutex_and_rwlock: Mutex, RwLock, dan Penanganan Poisoning
//
// Apa yang dipelajari:
// - `Mutex<T>` untuk akses eksklusif ke data bersama
// - Kontensi ringan dari beberapa thread yang berebut lock
// - `RwLock<T>`: banyak pembaca atau satu penulis
// - Menangani mutex yang terpoison setelah thread pemegang lock panik
//
// Output yang diharapkan:
// - Nilai mutex setelah diubah lewat lock guard
// - Hasil akhir dari banyak thread yang menambah penghitung
// - Nilai yang dibaca beberapa pembaca lalu diubah satu penulis
// - Bukti mutex tetap bisa dipulihkan walau sempat terpoison

use std::sync::{Arc, Mutex, RwLock};
use std::thread;

fn main() {
    println!("=== Mutex dasar ===");
    let angka = Mutex::new(10);
    {
        let mut guard = angka.lock().unwrap();
        *guard += 5;
        println!("  di dalam guard: {guard}");
    }
    println!("  setelah guard dijatuhkan: {}", *angka.lock().unwrap());

    println!("=== kontensi ringan antar thread ===");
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
    println!("  diharapkan 1000 (4 thread x 250)");

    println!("=== RwLock: banyak pembaca ===");
    let konfigurasi = RwLock::new(String::from("mode: baca saja"));
    thread::scope(|scope| {
        let pembaca_satu = scope.spawn(|| konfigurasi.read().unwrap().clone());
        let pembaca_dua = scope.spawn(|| konfigurasi.read().unwrap().len());
        println!("  pembaca 1 melihat: {}", pembaca_satu.join().unwrap());
        println!(
            "  pembaca 2 melihat panjang: {}",
            pembaca_dua.join().unwrap()
        );
    });

    println!("=== RwLock: satu penulis ===");
    thread::scope(|scope| {
        scope
            .spawn(|| {
                let mut tulis = konfigurasi.write().unwrap();
                *tulis = String::from("mode: tulis");
            })
            .join()
            .unwrap();
    });
    println!("  setelah write: {}", konfigurasi.read().unwrap());

    println!("=== poisoning ===");
    let terpoison = Arc::new(Mutex::new(99));
    let hook_normal = std::panic::take_hook();
    // Senyapkan pesan panic dari thread demo agar output tetap bersih.
    std::panic::set_hook(Box::new(|_| {}));
    let untuk_thread = Arc::clone(&terpoison);
    let handle = thread::spawn(move || {
        let _guard = untuk_thread.lock().unwrap();
        panic!("gagal saat masih memegang lock");
    });
    let hasil_join = handle.join();
    std::panic::set_hook(hook_normal);
    println!("  thread panik: {}", hasil_join.is_err());

    match terpoison.lock() {
        Ok(guard) => println!("  tidak terpoison: {guard}"),
        Err(poisoned) => {
            let guard = poisoned.into_inner();
            println!("  mutex terpoison, data diambil lewat into_inner: {guard}");
        }
    }

    println!("=== ringkasan ===");
    println!("  Mutex: satu pemegang pada satu waktu");
    println!("  RwLock: banyak pembaca, penulis tetap eksklusif");
    println!("  lock().unwrap() akan Err bila lock terpoison; into_inner menyelamatkan data");
}
