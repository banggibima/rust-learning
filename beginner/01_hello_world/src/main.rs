// Lesson hello_world: Hello World
//
// Apa yang dipelajari:
// - Macro `println!` dan `print!` untuk menulis ke stdout
// - Macro `format!` untuk membangun String tanpa langsung mencetak
// - Perbedaan `println!` (menambah newline) dan `print!`
// - Menjalankan program dengan `cargo run -p lesson_beginner_01_hello_world`
//
// Output yang diharapkan:
// Hello, World!
// Belajar Rust itu menyenangkan.
// 2 + 3 = 5
// Pesan: Halo, Bima!

fn main() {
    println!("=== Hello, World ===");

    // println! adalah macro, bukan fungsi biasa. Tanda `!` menandakan macro.
    println!("Hello, World!");

    // print! tidak menambahkan newline, jadi newline ditulis manual.
    print!("Belajar Rust ");
    println!("itu menyenangkan.");

    // format! mengembalikan String dan tidak mencetak apa pun.
    let a = 2;
    let b = 3;
    let hasil = format!("{a} + {b} = {}", a + b);
    println!("{hasil}");

    println!("=== Format Argumen ===");

    let nama = "Bima";
    // Beberapa cara memakai argumen pada format string.
    println!("Pesan: Halo, {}!", nama);
    println!("Pesan: Halo, {nama}!"); // inline variable
    println!("Debug print: {:?}", (1, "dua", 3.0));
    println!("Padding kanan: [{:>8}]", "kanan");
    println!("Angka dengan leading zero: {:04}", 42);

    println!("=== Selesai ===");
    // Program selesai normal. `cargo run` akan mengembalikan exit code 0.
}
