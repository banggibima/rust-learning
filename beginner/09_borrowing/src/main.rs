// Lesson borrowing: Borrowing
//
// Apa yang dipelajari:
// - Meminjam nilai dengan `&T` tanpa mengambil ownership
// - Aturan: banyak immutable borrow ATAU satu mutable borrow
// - `&mut T` untuk mengubah data yang dipinjam
// - Contoh kesalahan borrow diperlihatkan di komentar
//
// Output yang diharapkan:
// 'belajar rust' panjangnya 12
// r1 = bersama, r2 = bersama
// setelah scope: isi tambahan
// setelah urutkan: [1, 2, 3]
// jumlah: 6

fn main() {
    println!("=== Borrow Dasar ===");

    let teks = String::from("belajar rust");
    let panjang = hitung_panjang(&teks); // pinjam immutable
    println!("'{teks}' panjangnya {panjang}");

    println!("=== Banyak Immutable Borrow ===");

    let nilai = String::from("bersama");
    let r1 = &nilai;
    let r2 = &nilai;
    println!("r1 = {r1}, r2 = {r2}");

    println!("=== Satu Mutable Borrow ===");

    let mut data = String::from("isi");
    {
        let r = &mut data;
        r.push_str(" tambahan");
        println!("di dalam scope: {r}");
    }
    println!("setelah scope: {data}");

    println!("=== Aturan Borrow ===");

    // Pada satu waktu, boleh BANYAK &T ATAU SATU &mut T, tidak keduanya.
    // Contoh yang SALAH (uncomment untuk melihat error):
    //
    // let mut s = String::from("hi");
    // let r1 = &s;          // immutable borrow
    // let r2 = &mut s;      // ERROR: cannot borrow `s` as mutable
    // println!("{r1} {r2}");
    //
    // Juga salah:
    // let mut s = String::from("hi");
    // let r1 = &mut s;
    // let r2 = &mut s;      // ERROR: second mutable borrow
    println!("aturan: banyak &T XOR satu &mut T");

    println!("=== Borrow dan Function ===");

    let mut daftar = vec![3, 1, 2];
    urutkan(&mut daftar); // pinjam mutable
    println!("setelah urutkan: {daftar:?}");
    println!("jumlah: {}", jumlah(&daftar)); // pinjam immutable

    println!("=== Selesai ===");
}

fn hitung_panjang(s: &str) -> usize {
    s.chars().count()
}

// Terima `&mut [i32]` (slice) alih-alih `&mut Vec<i32>`: lebih umum dan
// Vec otomatis di-deref ke slice saat dipinjam.
fn urutkan(data: &mut [i32]) {
    data.sort();
}

fn jumlah(data: &[i32]) -> i32 {
    data.iter().sum()
}
