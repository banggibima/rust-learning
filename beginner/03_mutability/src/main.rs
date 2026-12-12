// Lesson mutability: Mutabilitas
//
// Apa yang dipelajari:
// - Variabel Rust immutable secara default
// - Keyword `mut` untuk mengizinkan perubahan
// - Reassign nilai dan mengapa default immutable lebih aman
//
// Output yang diharapkan:
// skor = 10
// skor setelah bonus = 15
// skor setelah dobel = 30
// total = 75000
// daftar = ["apel", "jeruk"]

fn main() {
    println!("=== Tanpa mut ===");

    // `skor` tidak bisa diubah. Baris berikut akan error jika di-uncomment:
    // skor = 20;
    // error[E0384]: cannot assign twice to immutable variable `skor`
    let skor = 10;
    println!("skor = {skor}");

    println!("=== Dengan mut ===");

    let mut skor = 10;
    println!("skor = {skor}");
    skor += 5; // reassignment diizinkan karena `mut`
    println!("skor setelah bonus = {skor}");
    skor *= 2;
    println!("skor setelah dobel = {skor}");

    println!("=== Kenapa Default Immutable? ===");

    // Default immutable mencegah perubahan tak sengaja dan memudahkan
    // reasoning tentang kode. Aktifkan `mut` hanya saat memang perlu.
    let harga = 25_000;
    let jumlah = 3;
    let total = harga * jumlah;
    println!("total = {total}");

    // `mut` juga diperlukan untuk memanggil method yang mengubah nilai.
    // Sengaja memakai `Vec::new()` + `push` agar terlihat efek `mut`.
    #[allow(clippy::vec_init_then_push)]
    {
        let mut daftar = Vec::new();
        daftar.push("apel");
        daftar.push("jeruk");
        println!("daftar = {daftar:?}");
    }

    // Mutability bersifat per-binding: cloning akan membuat binding baru
    // yang tetap immutable kecuali ditandai `mut`.
    let mut penghitung = 0;
    penghitung += 1;
    println!("penghitung = {penghitung}");

    println!("=== Selesai ===");
}
