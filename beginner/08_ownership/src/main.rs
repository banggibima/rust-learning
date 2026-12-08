// Lesson ownership: Ownership
//
// Apa yang dipelajari:
// - Copy vs move: tipe stack disalin, tipe heap dipindahkan
// - Fungsi yang mengambil ownership vs meminjam
// - `clone()` untuk menduplikasi data heap
// - Drop otomatis saat nilai keluar scope
//
// Output yang diharapkan:
// a = 5, b = 5
// s2 = halo
// diterima: data penting
// pesan2 masih hidup: data lain
// asli = asli, salinan = asli

fn main() {
    println!("=== Copy vs Move ===");

    let a = 5; // i32 implements Copy
    let b = a; // copy, `a` masih bisa dipakai
    println!("a = {a}, b = {b}");

    let s1 = String::from("halo"); // String tidak Copy
    let s2 = s1; // move: ownership pindah ke s2
    println!("s2 = {s2}");
    // println!("{s1}"); // ERROR: value borrowed here after move

    println!("=== Fungsi Mengambil Ownership ===");

    let pesan = String::from("data penting");
    ambil_ownership(pesan);
    // println!("{pesan}"); // ERROR: pesan sudah dipindahkan

    let pesan2 = String::from("data lain");
    ambil_referensi(&pesan2); // hanya meminjam
    println!("pesan2 masih hidup: {pesan2}");

    println!("=== Clone ===");

    let asli = String::from("asli");
    let salinan = asli.clone(); // duplikasi data heap
    println!("asli = {asli}, salinan = {salinan}");
    println!("keduanya independen");

    // Drop otomatis saat keluar scope.
    {
        let sementara = String::from("sementara");
        println!("di dalam scope: {sementara}");
    }
    println!("sementara sudah di-drop");

    println!("=== Move pada Struct ===");

    let kotak = Kotak {
        isi: String::from("berlian"),
    };
    let kotak2 = kotak; // seluruh struct dipindahkan
    println!("kotak2.isi = {}", kotak2.isi);
    // println!("{}", kotak.isi); // ERROR: kotak sudah dipindahkan

    println!("=== Selesai ===");
}

fn ambil_ownership(s: String) {
    println!("diterima: {s}");
    // s di-drop di akhir fungsi
}

fn ambil_referensi(s: &str) {
    println!("dipinjam: {s}");
}

struct Kotak {
    isi: String,
}
