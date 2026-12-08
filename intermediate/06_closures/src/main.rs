// Lesson closures: Fn, FnMut, FnOnce, move, dan Closure sebagai Nilai
//
// Apa yang dipelajari:
// - Perbedaan trait closure `Fn`, `FnMut`, dan `FnOnce`
// - Kata kunci `move` untuk memindahkan kepemilikan ke dalam closure
// - Mengirim closure sebagai argumen fungsi generic
// - Mengembalikan closure dari sebuah fungsi dengan `impl Fn`
//
// Output yang diharapkan:
// - Hasil closure yang hanya membaca, mengubah, dan mengonsumsi tangkapan
// - Deret nilai dari counter yang dikembalikan fungsi
// - Daftar angka yang diproses oleh closure sebagai argumen

fn apply_twice<F: Fn(i32) -> i32>(f: F, value: i32) -> i32 {
    f(f(value))
}

fn run_once<F: FnOnce() -> String>(f: F) -> String {
    f()
}

fn make_adder(amount: i32) -> impl Fn(i32) -> i32 {
    move |value| value + amount
}

fn make_counter(start: u32) -> impl FnMut() -> u32 {
    let mut current = start;
    move || {
        current += 1;
        current
    }
}

fn main() {
    println!("=== Closure Fn: hanya membaca ===");
    let basis = 10;
    let tambah_basis = |value: i32| value + basis;
    println!("  tambah_basis(5) = {}", tambah_basis(5));
    println!("  basis masih bisa dipakai: {basis}");

    println!("=== Closure FnMut: mengubah tangkapan ===");
    let mut total = 0;
    let mut akumulasi = |value: i32| {
        total += value;
        total
    };
    println!("  akumulasi(3) = {}", akumulasi(3));
    println!("  akumulasi(4) = {}", akumulasi(4));
    println!("  akumulasi(5) = {}", akumulasi(5));
    // `akumulasi` masih meminjam `total` secara mutable sampai baris ini.
    drop(akumulasi);
    println!("  total akhir = {total}");

    println!("=== Closure FnOnce: mengonsumsi tangkapan ===");
    let pesan = String::from("hanya bisa dipakai sekali");
    let sekali = move || {
        let panjang = pesan.len();
        format!("{pesan} ({panjang} karakter)")
    };
    println!("  {}", run_once(sekali));

    println!("=== move dan thread ===");
    let label = String::from("data milik main");
    let handle = std::thread::spawn(move || format!("thread menerima: {label}"));
    println!("  {}", handle.join().unwrap());

    println!("=== Closure sebagai argumen ===");
    let kuadrat = |value: i32| value * value;
    println!("  apply_twice(kuadrat, 3) = {}", apply_twice(kuadrat, 3));
    println!(
        "  apply_twice(|v| v + 1, 10) = {}",
        apply_twice(|v| v + 1, 10)
    );

    println!("=== Mengembalikan closure ===");
    let tambah_lima = make_adder(5);
    let tambah_seratus = make_adder(100);
    println!("  7 + 5 = {}", tambah_lima(7));
    println!("  7 + 100 = {}", tambah_seratus(7));

    let mut counter = make_counter(0);
    let deret: Vec<u32> = (0..4).map(|_| counter()).collect();
    println!("  deret counter: {deret:?}");

    println!("=== Menyimpan closure di dalam Vec ===");
    let operasi: Vec<Box<dyn Fn(i32) -> i32>> = vec![
        Box::new(|v| v + 1),
        Box::new(|v| v * 2),
        Box::new(|v| v - 3),
    ];
    let mut nilai = 4;
    for (index, f) in operasi.iter().enumerate() {
        nilai = f(nilai);
        println!("  setelah operasi ke-{}: {nilai}", index + 1);
    }
}
