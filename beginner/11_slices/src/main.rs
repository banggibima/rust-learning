// Lesson slices: Slice
//
// Apa yang dipelajari:
// - Slice `&[T]` dan `&mut [T]`
// - Range indexing dan variasi `..`
// - `split`, `windows`, dan `chunks`
// - Slice pada String dan batas UTF-8
//
// Output yang diharapkan:
// [2..4] = [30, 40], [..2] = [10, 20], [4..] = [50, 60]
// setelah ubah_nol: [1, 0, 0, 0, 5]
// kata pertama = 'satu'
// windows(3): [1, 2, 3] [2, 3, 4] ...
// jumlah angka = 210

fn main() {
    println!("=== Slice dari Array ===");

    let angka = [10, 20, 30, 40, 50, 60];
    let semua: &[i32] = &angka;
    let tengah = &angka[2..4];
    let awal = &angka[..2];
    let akhir = &angka[4..];
    println!("semua = {semua:?}");
    println!("[2..4] = {tengah:?}, [..2] = {awal:?}, [4..] = {akhir:?}");

    println!("=== Slice Mutable ===");

    let mut data = [1, 2, 3, 4, 5];
    ubah_nol(&mut data[1..4]);
    println!("setelah ubah_nol: {data:?}");

    println!("=== Slice String ===");

    let kalimat = String::from("satu dua tiga");
    let kata_pertama = &kalimat[..4];
    println!("kata pertama = '{kata_pertama}'");
    // Slicing string memakai byte index; batas harus valid UTF-8.

    println!("=== split ===");

    let baris = "apel,jeruk,mangga";
    let buah: Vec<&str> = baris.split(',').collect();
    println!("buah = {buah:?}");

    println!("=== windows dan chunks ===");

    let deret = [1, 2, 3, 4, 5, 6, 7];
    print!("windows(3): ");
    for w in deret.windows(3) {
        print!("{w:?} ");
    }
    println!();

    print!("chunks(3): ");
    for c in deret.chunks(3) {
        print!("{c:?} ");
    }
    println!();

    println!("=== Slice di Function ===");

    let total = jumlah(&angka);
    let total_kata = jumlah_kata(&kalimat);
    println!("jumlah angka = {total}");
    println!("jumlah kata kalimat = {total_kata}");

    println!("=== Selesai ===");
}

fn ubah_nol(slice: &mut [i32]) {
    for n in slice.iter_mut() {
        *n = 0;
    }
}

fn jumlah(data: &[i32]) -> i32 {
    data.iter().sum()
}

fn jumlah_kata(s: &str) -> usize {
    s.split_whitespace().count()
}
