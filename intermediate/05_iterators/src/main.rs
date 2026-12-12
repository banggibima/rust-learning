// Lesson iterators: map, filter, fold, zip, take, peekable, dan Custom Iterator
//
// Apa yang dipelajari:
// - Rangkaian adapter iterator: `map`, `filter`, `fold`, `zip`, `take`, `peekable`
// - Sifat lazy: adapter tidak berjalan sampai iterator dikonsumsi
// - Perbedaan iterator lazy dengan `collect` yang langsung mengeksekusi
// - Mengimplementasikan `Iterator` sendiri lewat trait `Iterator` dan `next`
//
// Output yang diharapkan:
// - Bukti bahwa `map` baru berjalan saat di-`collect`
// - Hasil filter, fold, zip, dan peek tanpa mengonsumsi elemen
// - Deret angka dari iterator `Counter` dan `Fib`

fn main() {
    let numbers = [1, 2, 3, 4, 5, 6];

    println!("=== Lazy vs collect ===");
    println!("sebelum iterator dibuat");
    let mut mapped = numbers.iter().map(|n| {
        println!("  map dieksekusi untuk {n}");
        n * 10
    });
    println!("iterator sudah dibuat, tetapi map belum berjalan");
    let first_three: Vec<i32> = mapped.by_ref().take(3).collect();
    println!("tiga hasil pertama: {first_three:?}");
    println!("sisa elemen yang belum dipetakan: {}", mapped.count());

    println!("=== filter dan fold ===");
    let genap: Vec<i32> = numbers.iter().copied().filter(|n| n % 2 == 0).collect();
    println!("bilangan genap: {genap:?}");
    // Sengaja memakai `fold` (bukan `sum`) untuk mendemokan akumulator manual.
    #[allow(clippy::unnecessary_fold)]
    let total: i32 = numbers.iter().fold(0, |acc, n| acc + n);
    println!("jumlah seluruh elemen (fold): {total}");
    let faktorial: i32 = (1..=5).product();
    println!("5! = {faktorial}");

    println!("=== zip ===");
    let nama = ["ani", "budi", "candra"];
    let skor = [88, 92, 75];
    for (nama, skor) in nama.iter().zip(skor.iter()) {
        println!("  {nama}: {skor}");
    }
    let total_skor: i32 = skor.iter().sum();
    println!("rata-rata: {:.2}", total_skor as f64 / skor.len() as f64);

    println!("=== peekable ===");
    let mut peekable = numbers.iter().peekable();
    while let Some(&nilai) = peekable.next() {
        match peekable.peek() {
            Some(berikut) => println!("  {nilai} -> berikutnya {berikut}"),
            None => println!("  {nilai} -> elemen terakhir"),
        }
    }

    println!("=== Custom iterator: Counter ===");
    let counter = Counter::new(5);
    let kuadrat: Vec<u32> = counter.map(|n| n * n).collect();
    println!("kuadrat 1..=5: {kuadrat:?}");

    println!("=== Custom iterator: Fib ===");
    let fib: Vec<u64> = Fib::new().take(10).collect();
    println!("sepuluh fibonacci pertama: {fib:?}");
}

struct Counter {
    current: u32,
    max: u32,
}

impl Counter {
    fn new(max: u32) -> Self {
        Self { current: 0, max }
    }
}

impl Iterator for Counter {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        if self.current < self.max {
            self.current += 1;
            Some(self.current)
        } else {
            None
        }
    }
}

struct Fib {
    a: u64,
    b: u64,
}

impl Fib {
    fn new() -> Self {
        Self { a: 0, b: 1 }
    }
}

impl Iterator for Fib {
    type Item = u64;

    fn next(&mut self) -> Option<u64> {
        let hasil = self.a;
        self.a = self.b;
        self.b += hasil;
        Some(hasil)
    }
}
