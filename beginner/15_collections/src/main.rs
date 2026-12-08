// Lesson collections: Collections
//
// Apa yang dipelajari:
// - Vec: push, insert, sort, retain
// - HashMap: insert, entry, get
// - BTreeMap: iterasi terurut berdasarkan key
// - VecDeque dan HashSet beserta operasi himpunan
//
// Output yang diharapkan:
// vec = [1, 2, 5, 7, 9]
// setelah retain = [1, 5, 7, 9]
// bima: 95
// apel = 25
// antrean = [0, 1, 2]
// irisan = [3, 4]

use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};

fn main() {
    println!("=== Vec ===");

    let mut angka = vec![5, 2, 9];
    angka.push(7);
    angka.insert(0, 1);
    angka.sort();
    println!("vec = {angka:?}");
    println!(
        "len = {}, first = {:?}, last = {:?}",
        angka.len(),
        angka.first(),
        angka.last()
    );
    angka.retain(|&n| n % 2 == 1); // hanya ganjil
    println!("setelah retain = {angka:?}");

    println!("=== HashMap ===");

    let mut skor: HashMap<&str, u32> = HashMap::new();
    skor.insert("bima", 90);
    skor.insert("ani", 85);
    *skor.entry("bima").or_insert(0) += 5; // update lewat entry
    println!("skor bima = {:?}", skor.get("bima"));
    println!("skor budi = {:?}", skor.get("budi"));

    // Iterasi HashMap tidak berurutan; urutkan key agar output deterministik.
    let mut nama_urut: Vec<&str> = skor.keys().copied().collect();
    nama_urut.sort();
    for nama in nama_urut {
        println!("{nama}: {}", skor.get(nama).copied().unwrap_or(0));
    }

    println!("=== BTreeMap ===");

    let mut stok: BTreeMap<&str, u32> = BTreeMap::new();
    stok.insert("mangga", 10);
    stok.insert("apel", 25);
    stok.insert("jeruk", 7);
    for (buah, jumlah) in &stok {
        println!("{buah} = {jumlah}");
    }
    println!("first_key_value = {:?}", stok.first_key_value());

    println!("=== VecDeque ===");

    let mut antrean: VecDeque<i32> = VecDeque::new();
    antrean.push_back(1);
    antrean.push_back(2);
    antrean.push_front(0);
    println!("antrean = {antrean:?}");
    println!(
        "pop_front = {:?}, pop_back = {:?}",
        antrean.pop_front(),
        antrean.pop_back()
    );
    println!("sisa = {antrean:?}");

    println!("=== HashSet ===");

    let a: HashSet<i32> = [1, 2, 3, 4].into_iter().collect();
    let b: HashSet<i32> = [3, 4, 5].into_iter().collect();

    let mut a_urut: Vec<i32> = a.iter().copied().collect();
    a_urut.sort();
    let mut b_urut: Vec<i32> = b.iter().copied().collect();
    b_urut.sort();
    let mut irisan: Vec<i32> = a.intersection(&b).copied().collect();
    irisan.sort();
    let mut gabungan: Vec<i32> = a.union(&b).copied().collect();
    gabungan.sort();

    println!("a = {a_urut:?}, b = {b_urut:?}");
    println!("irisan = {irisan:?}");
    println!("gabungan = {gabungan:?}");
    println!("a superset b? {}", a.is_superset(&b));

    println!("=== Selesai ===");
}
