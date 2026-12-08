// Lesson rc_and_arc: Rc, Rc::strong_count, RefCell dengan Rc, dan Arc + Thread
//
// Apa yang dipelajari:
// - `Rc<T>` memberi banyak pemilik pada satu nilai di satu thread
// - `Rc::strong_count` menunjukkan berapa pemilik yang masih hidup
// - Kombinasi `Rc<RefCell<T>>` untuk data bersama yang bisa diubah
// - `Arc<T>` sebagai versi atomik dari `Rc` yang aman dipakai antar thread
//
// Output yang diharapkan:
// - Perubahan jumlah pemilik `Rc` saat salinan dibuat dan dijatuhkan
// - Log bersama yang diisi lewat dua pemilik `Rc<RefCell<...>>`
// - Total penghitung dari beberapa thread yang berbagi `Arc<Mutex<...>>`

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::thread;

struct SharedLog {
    entries: RefCell<Vec<String>>,
}

impl SharedLog {
    fn new() -> Self {
        Self {
            entries: RefCell::new(Vec::new()),
        }
    }

    fn push(&self, entry: &str) {
        self.entries.borrow_mut().push(String::from(entry));
    }

    fn snapshot(&self) -> Vec<String> {
        self.entries.borrow().clone()
    }
}

fn main() {
    println!("=== Rc dan strong_count ===");
    let data = Rc::new(String::from("konfigurasi"));
    println!("  count awal: {}", Rc::strong_count(&data));
    {
        let pemilik_kedua = Rc::clone(&data);
        println!("  count setelah clone: {}", Rc::strong_count(&data));
        {
            let _pemilik_ketiga = Rc::clone(&pemilik_kedua);
            println!("  count di scope terdalam: {}", Rc::strong_count(&data));
        }
        println!("  count setelah satu drop: {}", Rc::strong_count(&data));
        println!("  isi tetap: {pemilik_kedua}");
    }
    println!(
        "  count setelah semua clone drop: {}",
        Rc::strong_count(&data)
    );

    println!("=== Rc<RefCell<T>>: data bersama yang bisa diubah ===");
    let log = Rc::new(SharedLog::new());
    let alice = Rc::clone(&log);
    let bob = Rc::clone(&log);

    alice.push("alice: mulai bekerja");
    bob.push("bob: menunggu giliran");
    alice.push("alice: selesai");

    for (index, entry) in log.snapshot().iter().enumerate() {
        println!("  {}. {entry}", index + 1);
    }
    println!("  jumlah pemilik log: {}", Rc::strong_count(&log));

    println!("=== Rc bersifat single thread ===");
    println!("  Rc tidak implement Send, jadi tidak boleh dikirim ke thread lain");
    println!("  gunakan Arc bila data harus dibagi antar thread");

    println!("=== Arc + thread ===");
    let counter = Arc::new(Mutex::new(0));
    let mut handles = Vec::new();
    for worker in 1..=3 {
        let shared = Arc::clone(&counter);
        handles.push(thread::spawn(move || {
            for _ in 0..worker {
                *shared.lock().unwrap() += 1;
            }
        }));
    }
    for handle in handles {
        handle.join().unwrap();
    }
    println!("  total counter: {}", *counter.lock().unwrap());
    println!("  strong_count Arc akhir: {}", Arc::strong_count(&counter));

    println!("=== Ringkasan ===");
    println!("  Rc: murah, non-atomik, hanya satu thread");
    println!("  Arc: atomik, aman antar thread, sedikit lebih mahal");
}
