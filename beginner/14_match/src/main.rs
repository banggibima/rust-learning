// Lesson match: Match
//
// Apa yang dipelajari:
// - `match` dengan literal, range, dan wildcard
// - Match guard (`if`) dan binding dengan `@`
// - `match` pada Option dan Result
// - `if let` dan `while let` untuk pattern tunggal
//
// Output yang diharapkan:
// 0 -> nol
// 7 -> satuan
// 13 -> puluhan
// genap positif (4)
// 25 sedang
// stok aman: 12
// '42' -> 42

fn main() {
    println!("=== Match Dasar ===");

    for n in [0, 1, 7, 13, -3] {
        let label = match n {
            0 => "nol",
            1..=9 => "satuan",
            10..=99 => "puluhan",
            _ => "lainnya",
        };
        println!("{n} -> {label}");
    }

    println!("=== Match dengan Guard ===");

    for n in [4, 7, 20, -8] {
        let jenis = match n {
            x if x < 0 => format!("negatif ({x})"),
            x if x % 2 == 0 => format!("genap positif ({x})"),
            x => format!("ganjil positif ({x})"),
        };
        println!("{jenis}");
    }

    println!("=== Binding dengan @ ===");

    for n in [5, 25, 100] {
        match n {
            kecil @ 1..=10 => println!("{kecil} kecil"),
            sedang @ 11..=50 => println!("{sedang} sedang"),
            besar => println!("{besar} besar"),
        }
    }

    println!("=== Match pada Option ===");

    let stok = Some(12);
    match stok {
        Some(0) => println!("habis"),
        Some(n) if n < 5 => println!("stok rendah: {n}"),
        Some(n) => println!("stok aman: {n}"),
        None => println!("tidak diketahui"),
    }

    println!("=== Match pada Result ===");

    for teks in ["42", "abc"] {
        match teks.parse::<i32>() {
            Ok(n) => println!("'{teks}' -> {n}"),
            Err(e) => println!("'{teks}' -> error: {e}"),
        }
    }

    println!("=== if let dan while let ===");

    if let Some(n) = stok {
        println!("if let menangkap {n}");
    }

    let mut antrean = vec![1, 2, 3];
    while let Some(item) = antrean.pop() {
        print!("{item} ");
    }
    println!("<- habis");

    println!("=== Selesai ===");
}
