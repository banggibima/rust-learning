// Lesson variables: Variabel dan Type Inference
//
// Apa yang dipelajari:
// - Deklarasi `let` dan binding nama ke nilai
// - Type inference: compiler menebak tipe dari pemakaian
// - Anotasi tipe eksplisit saat inference tidak cukup
// - Shadowing: mendeklarasikan ulang nama yang sama
//
// Output yang diharapkan:
// umur = 20 (i32)
// tinggi = 172.5
// aktif = true
// total = 42, rasio = 10.5
// nilai setelah shadow ke String = 6

fn main() {
    println!("=== Variabel Dasar ===");

    let umur = 20; // default integer adalah i32
    let tinggi = 172.5; // default float adalah f64
    let aktif = true;
    println!("umur = {umur} (i32)");
    println!("tinggi = {tinggi}");
    println!("aktif = {aktif}");

    println!("=== Type Inference ===");

    // Compiler menyimpulkan tipe dari operasi yang dilakukan.
    let total = 10 + 32; // i32
    let rasio = total as f64 / 4.0; // f64
    println!("total = {total}, rasio = {rasio}");

    // Anotasi eksplisit saat tipe perlu dikunci.
    let populasi: u64 = 275_000_000;
    let suhu: f32 = -3.5;
    println!("populasi = {populasi}, suhu = {suhu}");

    println!("=== Shadowing ===");

    let nilai = 5;
    println!("nilai awal = {nilai}");

    // Shadowing membuat binding BARU, bukan mengubah nilai lama.
    let nilai = nilai + 1;
    println!("setelah shadow +1 = {nilai}");

    // Shadowing boleh mengganti tipe; reassignment biasa tidak.
    let nilai = nilai.to_string();
    println!("nilai setelah shadow ke String = {nilai}");

    // Scope dalam blok juga menghasilkan binding baru.
    let panjang = {
        let nilai = "teks";
        nilai.len()
    };
    println!("panjang teks = {panjang}");

    // Variabel dengan nama sama boleh berbeda tipe setelah shadowing.
    let data = 100;
    let data = data as f64 / 3.0;
    println!("data setelah shadow = {data:.2}");

    println!("=== Selesai ===");
}
