// Lesson strings: String
//
// Apa yang dipelajari:
// - Perbedaan `String` (owned, heap) dan `&str` (borrowed)
// - `push`, `push_str`, concat dengan `+`, dan `format!`
// - Iterasi `chars()` vs `bytes()`
// - Slicing aman pada String dan konsep UTF-8
//
// Output yang diharapkan:
// s = Halo Rust!
// c = selamat pagi
// chars = 10
// bytes = 13
// [0..4] = 'Halo'
// 'é' bytes = 2, chars = 1

fn main() {
    println!("=== String vs &str ===");

    let literal: &str = "teks statis"; // &str, biasanya di binary
    let owned: String = String::from("teks dinamis"); // String, di heap
    println!("literal = {literal}");
    println!("owned = {owned}, panjang = {}", owned.len());

    println!("=== push dan push_str ===");

    let mut s = String::new();
    s.push_str("Halo");
    s.push(' ');
    s.push_str("Rust");
    s.push('!');
    println!("s = {s}");

    println!("=== Concat dan format! ===");

    let a = String::from("selamat");
    let b = "pagi";
    // `+` mengambil ownership `a`; `b` dirujuk.
    let c = a + " " + b;
    println!("c = {c}");
    // format! tidak mengambil ownership.
    let d = format!("{} {}", "belajar", "string");
    println!("d = {d}");

    println!("=== chars dan bytes ===");

    let kata = "Halo, 世界";
    println!("chars = {}", kata.chars().count());
    println!("bytes = {}", kata.len());
    print!("chars: ");
    for ch in kata.chars() {
        print!("[{ch}]");
    }
    println!();
    print!("bytes: ");
    for byte in kata.bytes().take(6) {
        print!("{byte} ");
    }
    println!();

    println!("=== Slicing Aman ===");

    let teks = "Halo, dunia!";
    let awal = &teks[0..4]; // batas byte valid (ASCII)
    println!("[0..4] = '{awal}'");
    // Slicing di tengah char UTF-8 akan panic:
    // &"世界"[0..2] -> byte index 2 is not a char boundary
    let cek = teks.get(0..4);
    println!("get(0..4) = {cek:?}");

    println!("=== Method Umum ===");

    let kalimat = "  Rust itu cepat  ";
    println!("trim = '{}'", kalimat.trim());
    println!("uppercase = '{}'", kalimat.trim().to_uppercase());
    println!("contains \"itu\" = {}", kalimat.contains("itu"));
    println!("replace = '{}'", kalimat.trim().replace("cepat", "aman"));
    println!(
        "split_whitespace = {:?}",
        kalimat.split_whitespace().collect::<Vec<_>>()
    );

    println!("=== UTF-8 ===");

    // String di Rust selalu valid UTF-8. Indeks byte tidak setara indeks
    // karakter, jadi gunakan chars() atau char_indices().
    let contoh = "é";
    println!(
        "'{contoh}' bytes = {}, chars = {}",
        contoh.len(),
        contoh.chars().count()
    );

    println!("=== Selesai ===");
}
