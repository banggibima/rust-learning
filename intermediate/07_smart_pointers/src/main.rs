// Lesson smart_pointers: Konsep Deref, Drop, Box Rekursif, dan Rc vs Arc
//
// Apa yang dipelajari:
// - Trait `Deref` membuat tipe buatan sendiri bisa dipakai seperti reference
// - Trait `Drop` menjalankan kode pembersihan saat nilai keluar dari scope
// - `Box` memutus siklus ukuran tak terhingga pada tipe rekursif
// - Perbedaan `Rc` (satu thread) dan `Arc` (antar thread)
//
// Output yang diharapkan:
// - Deref coercion lewat `MyBox` ke `String`
// - Urutan pesan `Drop` saat scope berakhir
// - Hasil evaluasi ekspresi rekursif berbasis `Box`
// - Jumlah pemilik `Rc` dan pemakaian `Arc` di thread lain

use std::ops::Deref;
use std::rc::Rc;
use std::sync::Arc;
use std::thread;

struct MyBox<T>(T);

impl<T> MyBox<T> {
    fn new(value: T) -> Self {
        MyBox(value)
    }
}

impl<T> Deref for MyBox<T> {
    type Target = T;

    fn deref(&self) -> &T {
        &self.0
    }
}

struct Tracker {
    name: &'static str,
}

impl Drop for Tracker {
    fn drop(&mut self) {
        println!("  drop Tracker '{}'", self.name);
    }
}

#[derive(Debug)]
enum Expr {
    Num(i64),
    Add(Box<Expr>, Box<Expr>),
    Mul(Box<Expr>, Box<Expr>),
}

fn eval(expr: &Expr) -> i64 {
    match expr {
        Expr::Num(value) => *value,
        Expr::Add(left, right) => eval(left) + eval(right),
        Expr::Mul(left, right) => eval(left) * eval(right),
    }
}

fn main() {
    println!("=== Deref ===");
    let boxed_text = MyBox::new(String::from("deref bekerja"));
    // Deref coercion: &MyBox<String> -> &String -> &str
    let panjang: usize = boxed_text.len();
    println!("  isi: {}", &*boxed_text);
    println!("  panjang: {panjang}");

    println!("=== Drop ===");
    {
        let _pertama = Tracker { name: "pertama" };
        let _kedua = Tracker { name: "kedua" };
        println!("  dua Tracker hidup di dalam blok");
    }
    println!("  blok selesai, semua Tracker sudah di-drop");

    println!("=== Box pada tipe rekursif ===");
    // 2 * (3 + 4) + 5
    let expr = Expr::Add(
        Box::new(Expr::Mul(
            Box::new(Expr::Num(2)),
            Box::new(Expr::Add(Box::new(Expr::Num(3)), Box::new(Expr::Num(4)))),
        )),
        Box::new(Expr::Num(5)),
    );
    println!("  hasil eval: {}", eval(&expr));
    println!(
        "  ukuran Expr: {} byte, ukuran Box<Expr>: {} byte",
        std::mem::size_of::<Expr>(),
        std::mem::size_of::<Box<Expr>>()
    );

    println!("=== Rc: banyak pemilik di satu thread ===");
    let shared_nama = Rc::new(String::from("data bersama"));
    println!("  strong_count awal: {}", Rc::strong_count(&shared_nama));
    {
        let salinan_satu = Rc::clone(&shared_nama);
        let _salinan_dua = Rc::clone(&shared_nama);
        println!(
            "  strong_count di dalam blok: {}",
            Rc::strong_count(&salinan_satu)
        );
        println!("  isi sama: {}", salinan_satu);
    }
    println!(
        "  strong_count setelah blok: {}",
        Rc::strong_count(&shared_nama)
    );

    println!("=== Arc: pemilik bersama antar thread ===");
    let daftar = Arc::new(vec![10, 20, 30]);
    let untuk_thread = Arc::clone(&daftar);
    let handle = thread::spawn(move || untuk_thread.iter().sum::<i32>());
    let total = handle.join().unwrap();
    println!("  total dari thread: {total}");
    println!("  strong_count Arc: {}", Arc::strong_count(&daftar));
    println!(
        "  Rc dipakai untuk single thread, Arc untuk multi thread (atomik, sedikit lebih mahal)"
    );
}
