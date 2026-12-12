// Lesson performance_optimization: Optimisasi Performa
//
// Apa yang dipelajari:
// - with_capacity vs push tanpa reservasi
// - Iterasi lewat iterator vs index loop
// - Vec vs LinkedList: konsep locality dan alokasi
// - Mengukur dengan Instant dan peran black_box
//
// Output yang diharapkan: perbandingan waktu tercetak dengan selisih yang
// masuk akal; program selesai cepat tanpa panic.

use std::collections::LinkedList;
use std::hint::black_box;
use std::time::Instant;

const N: usize = 200_000;
const LIST_N: usize = 20_000;

fn main() {
    println!("=== Vec: tanpa capacity vs with_capacity ===");
    let start = Instant::now();
    let mut without = Vec::new();
    for index in 0..N {
        without.push(index as u64);
    }
    let without_time = start.elapsed();

    let start = Instant::now();
    let mut with = Vec::with_capacity(N);
    for index in 0..N {
        with.push(index as u64);
    }
    let with_time = start.elapsed();

    println!(
        "  tanpa capacity : {without_time:?} (len {})",
        without.len()
    );
    println!("  with_capacity  : {with_time:?} (len {})", with.len());
    println!("  Reservasi awal menghindari realokasi dan penyalinan berulang.");

    println!("=== iterator vs index loop ===");
    let data: Vec<u64> = (0..N as u64).collect();

    let start = Instant::now();
    let mut indexed_sum = 0u64;
    // Loop indeks sengaja dipertahankan untuk dibandingkan dengan iterator.
    #[allow(clippy::needless_range_loop)]
    for index in 0..data.len() {
        indexed_sum = indexed_sum.wrapping_add(black_box(data[index]));
    }
    let index_time = start.elapsed();

    let start = Instant::now();
    let iter_sum = data
        .iter()
        .fold(0u64, |acc, value| acc.wrapping_add(black_box(*value)));
    let iter_time = start.elapsed();

    // black_box mencegah compiler membuang perhitungan yang hasilnya
    // tidak dipakai, sehingga pengukuran lebih jujur.
    black_box(indexed_sum);
    black_box(iter_sum);
    println!("  index loop : {index_time:?} (checksum {indexed_sum})");
    println!("  iterator   : {iter_time:?} (checksum {iter_sum})");
    println!("  Iterator biasanya setara atau lebih cepat karena bounds check");
    println!("  bisa dihilangkan dan auto-vectorization lebih mudah.");

    println!("=== Vec vs LinkedList (push belakang) ===");
    let start = Instant::now();
    let mut vector = Vec::with_capacity(LIST_N);
    for index in 0..LIST_N {
        vector.push(index as u64);
    }
    let vec_time = start.elapsed();

    let start = Instant::now();
    let mut list = LinkedList::new();
    for index in 0..LIST_N {
        list.push_back(index as u64);
    }
    let list_time = start.elapsed();

    println!("  Vec        : {vec_time:?} ({} elemen)", vector.len());
    println!("  LinkedList : {list_time:?} ({} elemen)", list.len());
    println!("  LinkedList mengalokasikan satu node per elemen, sehingga");
    println!("  lebih lambat dan buruk untuk cache locality.");

    println!("=== traversal ===");
    let start = Instant::now();
    let vec_total: u64 = vector.iter().sum();
    let vec_walk = start.elapsed();

    let start = Instant::now();
    let list_total: u64 = list.iter().sum();
    let list_walk = start.elapsed();
    println!("  Vec sum        : {vec_walk:?} -> {vec_total}");
    println!("  LinkedList sum : {list_walk:?} -> {list_total}");
    println!("  Data Vec berurutan di memori; node LinkedList tersebar di heap.");

    println!("=== catatan ===");
    println!("  Ukur sebelum mengoptimalkan; jangan menebak.");
    println!("  Prioritaskan struktur data dan algoritma sebelum micro-tuning.");
    println!("  Hasil Instant bisa berubah antar mesin dan antar run.");
    println!("=== selesai ===");
}
