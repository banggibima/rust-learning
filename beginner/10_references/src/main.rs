// Lesson references: Reference
//
// Apa yang dipelajari:
// - Perbedaan `&T` dan `&mut T`
// - Dereference dengan `*` dan auto-deref
// - Reference ke struct dan field-nya
// - Lifetime elision pada fungsi yang mengembalikan reference
//
// Output yang diharapkan:
// r = 10, *r = 10
// nilai setelah lewat &mut = 15
// x = 42, *y = 42, **z = 42
// kata pertama = pemrograman
// 6 karakter awal = pemrog

fn main() {
    println!("=== Reference vs Mutable Reference ===");

    let angka = 10;
    let r = &angka; // &T
    println!("r = {r}, *r = {}", *r);

    let mut nilai = 5;
    let rm = &mut nilai;
    *rm += 10; // dereference untuk mengubah nilai
    println!("nilai setelah lewat &mut = {nilai}");

    println!("=== Dereference ===");

    let x = 42;
    let y = &x;
    let z = &&x;
    println!("x = {x}, *y = {}, **z = {}", *y, **z);

    // Auto-deref: method bisa dipanggil tanpa `*` eksplisit.
    let teks = String::from("halo");
    let rt = &teks;
    println!("panjang = {}", rt.len());

    println!("=== Reference ke Field Struct ===");

    let user = User {
        nama: String::from("Bima"),
        umur: 25,
    };
    let nama_ref = &user.nama;
    let umur_ref = &user.umur;
    println!("nama = {nama_ref}, umur = {umur_ref}");
    println!("umur + 1 = {}", *umur_ref + 1);

    println!("=== Reference di Function ===");

    let kata = String::from("pemrograman");
    let awal = first_word(&kata);
    println!("kata pertama = {awal}");

    println!("=== Lifetime Elision (singkat) ===");

    // Compiler menerapkan lifetime elision:
    // fn first_word(s: &str) -> &str
    // dianggap: fn first_word<'a>(s: &'a str) -> &'a str
    // Output borrow hidup selama input borrow.
    let potong = potong_awal(&kata, 6);
    println!("6 karakter awal = {potong}");

    println!("=== Selesai ===");
}

struct User {
    nama: String,
    umur: u32,
}

fn first_word(s: &str) -> &str {
    match s.find(' ') {
        Some(pos) => &s[..pos],
        None => s,
    }
}

fn potong_awal(s: &str, n: usize) -> &str {
    // Aman terhadap UTF-8: cari batas char.
    match s.char_indices().nth(n) {
        Some((idx, _)) => &s[..idx],
        None => s,
    }
}
