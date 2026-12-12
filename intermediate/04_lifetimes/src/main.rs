// Lesson lifetimes: Anotasi Lifetime, Struct Berisi Reference, dan Elision
//
// Apa yang dipelajari:
// - Anotasi lifetime eksplisit pada fungsi yang mengembalikan reference
// - Struct yang menyimpan reference beserta parameter lifetime-nya
// - Aturan elision sehingga anotasi sering tidak perlu ditulis
// - Lifetime `'static` dan hubungan antar beberapa lifetime
//
// Output yang diharapkan:
// - String terpanjang dari dua pilihan
// - Kutipan dari struct `Excerpt` dan bagian yang diumumkan
// - Kata pertama hasil elision
// - Penjelasan singkat kapan anotasi wajib ditulis

/// Tanpa `'a`, compiler tidak tahu hasil pinjaman berasal dari `x` atau `y`.
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() >= y.len() { x } else { y }
}

/// Elision: satu-satunya parameter reference adalah sumber hasil,
/// jadi `fn first_word(s: &str) -> &str` sama dengan versi beranotasi.
fn first_word(s: &str) -> &str {
    s.split_whitespace().next().unwrap_or("")
}

struct Excerpt<'a> {
    part: &'a str,
    source: &'a str,
}

impl<'a> Excerpt<'a> {
    fn new(part: &'a str, source: &'a str) -> Self {
        Self { part, source }
    }

    /// Elision pada method: `&self` menentukan lifetime hasil, bukan `'a`.
    fn preview(&self) -> &str {
        self.part
    }

    /// Di sini hasil sengaja dikembalikan dengan `'a` karena berasal dari field,
    /// bukan dari pinjaman `&self`.
    fn full_text(&self) -> &'a str {
        self.source
    }
}

/// Beberapa reference sekaligus: hanya lifetime yang muncul di output (`'a`)
/// yang perlu diberi nama, `_second` cukup memakai lifetime elided.
fn pick_first<'a>(first: &'a str, _second: &str) -> &'a str {
    first
}

fn static_label() -> &'static str {
    "label ini hidup selama program berjalan"
}

fn main() {
    println!("=== Anotasi eksplisit pada fungsi ===");
    let left = String::from("rustacean");
    let right = "ferris";
    let winner = longest(&left, right);
    println!("terpanjang: {winner} ({} karakter)", winner.len());

    {
        let pendek = String::from("abc");
        println!("terpanjang: {}", longest(&left, &pendek));
    }

    println!("=== Struct dengan reference ===");
    let source = String::from("Lifetime membuat pinjaman eksplisit dan aman.");
    let excerpt = Excerpt::new("pinjaman eksplisit", &source);
    println!("preview   : {}", excerpt.preview());
    println!("full text : {}", excerpt.full_text());

    println!("=== Elision pada fungsi biasa ===");
    let kalimat = "belajar lifetime itu bertahap";
    println!("kata pertama: {}", first_word(kalimat));

    println!("=== Beberapa lifetime sekaligus ===");
    let a = String::from("pertama");
    {
        let b = String::from("kedua");
        println!("dipilih: {}", pick_first(&a, &b));
    }

    println!("=== Lifetime 'static ===");
    println!("{}", static_label());

    println!("=== Ringkasan ===");
    println!("anotasi wajib saat hasil bisa berasal dari lebih dari satu input");
    println!("elision bekerja untuk `&self`, satu input reference, dan `&'static`");
    println!("panjang akhir excerpt: {} karakter", excerpt.part.len());
}
