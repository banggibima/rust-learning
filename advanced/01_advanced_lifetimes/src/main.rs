// Lesson advanced_lifetimes: Lifetime Lanjutan
//
// Apa yang dipelajari:
// - Lifetime pada struct dan impl block
// - Lifetime bound 'a pada fungsi generik
// - Referensi 'static
// - Higher-Ranked Trait Bound (HRTB) dengan for<'a>
// - Lifetime pada method yang mengembalikan referensi
//
// Output yang diharapkan: setiap bagian mencetak hasil yang valid tanpa panic,
// menunjukkan bagaimana compiler menjaga referensi tetap hidup cukup lama.

use std::fmt::Display;

// Struct yang meminjam data: tidak memiliki String, hanya &'a str.
#[derive(Debug)]
struct Excerpt<'a> {
    part: &'a str,
}

impl<'a> Excerpt<'a> {
    fn new(part: &'a str) -> Self {
        Self { part }
    }

    // Mengembalikan referensi dengan lifetime 'a milik struct,
    // bukan lifetime dari &self. Inilah bedanya dengan elision biasa.
    fn part(&self) -> &'a str {
        self.part
    }

    // `announcement` hidup lebih pendek, tetapi hasilnya tetap 'a.
    fn announce(&self, announcement: &str) -> &'a str {
        println!("  Perhatian: {announcement}");
        self.part
    }
}

// Kedua input harus hidup minimal selama 'a yang sama.
fn longest<'a>(left: &'a str, right: &'a str) -> &'a str {
    if left.len() >= right.len() {
        left
    } else {
        right
    }
}

// 'static berarti data hidup sepanjang program, misalnya string literal.
fn program_name() -> &'static str {
    "rust-learning"
}

static MOTTO: &str = "tanpa data race, tanpa segfault";

// HRTB: closure harus bisa dipanggil untuk referensi ber-lifetime apa pun.
fn apply_to_all<F>(items: &[&str], f: F) -> Vec<String>
where
    F: for<'a> Fn(&'a str) -> String,
{
    items.iter().map(|s| f(s)).collect()
}

fn print_pair<A: Display, B: Display>(a: &A, b: &B) {
    println!("  {a} <-> {b}");
}

fn main() {
    println!("=== lifetime pada struct dan impl ===");
    let novel = String::from("Rust membuat memori aman. Borrow checker membantu.");
    let first_sentence = novel.split('.').next().unwrap();
    let excerpt = Excerpt::new(first_sentence);
    println!("  excerpt: {:?}", excerpt.part());
    println!(
        "  hasil announce: {:?}",
        excerpt.announce("ini hanya sementara")
    );

    println!("=== lifetime bound pada fungsi generik ===");
    let text_a = String::from("kalimat panjang sekali");
    let text_b = String::from("pendek");
    let chosen = longest(&text_a, &text_b);
    println!("  longest: {chosen:?}");
    // `chosen` hanya boleh dipakai selama text_a dan text_b masih hidup.
    // Di scope dalam ini, kedua String masih hidup.
    {
        let temp = String::from("sementara tetapi cukup panjang");
        let inner = longest(&text_a, &temp);
        println!("  longest dengan nilai lokal: {inner:?}");
    }

    println!("=== referensi 'static ===");
    println!("  nama program : {}", program_name());
    println!("  motto        : {MOTTO}");
    let static_ref: &'static str = "literal disimpan di binary";
    println!("  static_ref   : {static_ref}");

    println!("=== HRTB for<'a> Fn(&'a str) ===");
    let words = ["alpha", "beta", "gamma"];
    let upper = apply_to_all(&words, |s: &str| s.to_uppercase());
    let lengths = apply_to_all(&words, |s: &str| format!("{} huruf", s.len()));
    println!("  upper  : {upper:?}");
    println!("  lengths: {lengths:?}");

    println!("=== lifetime pada method ===");
    let stored = excerpt.part();
    println!("  stored masih valid: {stored:?}");
    print_pair(&excerpt.part(), &excerpt.part().len());
    print_pair(&program_name(), &MOTTO);

    println!("=== selesai ===");
    println!("  Semua referensi dijaga oleh compiler, bukan oleh runtime.");
}
