// Lesson data_types: Tipe Data
//
// Apa yang dipelajari:
// - Integer, float, bool, dan char
// - Tuple dan array
// - Method pengecekan overflow (checked/wrapping/saturating/overflowing)
// - Casting antar tipe numerik dengan `as`
//
// Output yang diharapkan:
// checked_add(1) = None
// wrapping_add(1) = 0
// kordinat = (12.5, -4.25)
// rata-rata = 81.00
// 300 as u8 = 44

fn main() {
    println!("=== Integer ===");

    let kecil: i8 = -128;
    let sedang: i32 = 2_000_000_000;
    let besar: u64 = 18_000_000_000_000_000_000;
    println!("i8 = {kecil}, i32 = {sedang}, u64 = {besar}");

    // Operasi overflow dicek dengan method eksplisit (tidak panic).
    let maks: u8 = 255;
    println!("checked_add(1) = {:?}", maks.checked_add(1));
    println!("wrapping_add(1) = {}", maks.wrapping_add(1));
    println!("saturating_add(1) = {}", maks.saturating_add(1));
    println!("overflowing_add(1) = {:?}", maks.overflowing_add(1));

    println!("=== Float ===");

    // Pakai konstanta std daripada menulis 3.14159 (clippy::approx_constant).
    let pi: f64 = std::f64::consts::PI;
    let negatif: f32 = -2.5;
    println!("pi = {pi}, negatif = {negatif}");
    println!("pi dibulatkan = {}", pi.round());
    println!("akar 2 = {:.4}", 2.0_f64.sqrt());

    println!("=== Bool dan Char ===");

    let aktif: bool = true;
    let huruf: char = 'R';
    let emoji: char = '🦀';
    println!("aktif = {aktif}, huruf = {huruf}, emoji = {emoji}");
    println!("huruf uppercase = {}", huruf.to_ascii_uppercase());

    println!("=== Tuple ===");

    let kordinat: (f64, f64) = (12.5, -4.25);
    let (x, y) = kordinat; // destructuring
    println!("kordinat = {kordinat:?}, x = {x}, y = {y}");
    println!("x via indeks = {}", kordinat.0);

    println!("=== Array ===");

    let nilai: [i32; 5] = [70, 85, 90, 60, 100];
    println!("array = {nilai:?}, panjang = {}", nilai.len());
    println!("nilai[0] = {}, nilai[4] = {}", nilai[0], nilai[4]);
    let total: i32 = nilai.iter().sum();
    println!("rata-rata = {:.2}", total as f64 / nilai.len() as f64);

    println!("=== Casting ===");

    let desimal = 42.9_f64;
    let bulat = desimal as i32; // truncation, bukan pembulatan
    let balik = bulat as f64;
    println!("{desimal} as i32 = {bulat}");
    println!("{bulat} as f64 = {balik}");
    println!("300 as u8 = {}", 300_i32 as u8); // wrap-around ke 44

    println!("=== Selesai ===");
}
