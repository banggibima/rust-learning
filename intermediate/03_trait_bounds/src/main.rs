// Lesson trait_bounds: Where Clause, Multiple Bounds, impl Trait, dan Bound pada Method
//
// Apa yang dipelajari:
// - Menulis `where` clause untuk bound yang panjang
// - Memasang beberapa bound sekaligus pada satu parameter tipe
// - `impl Trait` di posisi argumen dan posisi return
// - Bound yang hanya berlaku pada method atau blok `impl` tertentu
//
// Output yang diharapkan:
// - Ringkasan artikel dan tweet dengan format berbeda
// - Gabungan ringkasan dengan nilai yang bisa ditampilkan
// - Nilai terbesar yang sekaligus bisa dicetak dan dibandingkan
// - Isi container yang hanya bisa ditampilkan bila elemennya `Display`
// - Sapaan dari closure hasil `impl Trait`

use std::fmt::Display;

trait Summary {
    fn author(&self) -> &str;
    fn summarize(&self) -> String;
}

struct Article {
    title: String,
    author: String,
    word_count: usize,
}

struct Tweet {
    user: String,
    body: String,
}

impl Summary for Article {
    fn author(&self) -> &str {
        &self.author
    }

    fn summarize(&self) -> String {
        format!(
            "{} oleh {} ({} kata)",
            self.title, self.author, self.word_count
        )
    }
}

impl Summary for Tweet {
    fn author(&self) -> &str {
        &self.user
    }

    fn summarize(&self) -> String {
        format!("@{}: {}", self.user, self.body)
    }
}

/// `where` clause: bound ditulis terpisah agar signature tetap terbaca.
fn combine<T, U>(summary: T, extra: U) -> String
where
    T: Summary,
    U: Display,
{
    format!("{} [{}]", summary.summarize(), extra)
}

/// Multiple bounds: `T` harus bisa dibandingkan, dicetak, dan disalin.
fn largest<T>(items: &[T]) -> T
where
    T: PartialOrd + Display + Copy,
{
    let mut max = items[0];
    for &item in items {
        if item > max {
            max = item;
        }
    }
    max
}

/// `impl Trait` di posisi return: tipe konkret disembunyikan, closure tetap bisa dipanggil.
fn make_greeter(greeting: &'static str) -> impl Fn(&str) -> String {
    move |name| format!("{greeting}, {name}!")
}

struct Container<T> {
    items: Vec<T>,
}

/// Bound hanya pada blok `impl` ini: `show_all` butuh `T: Display`.
impl<T: Display> Container<T> {
    fn show_all(&self) -> String {
        self.items
            .iter()
            .map(|item| item.to_string())
            .collect::<Vec<_>>()
            .join(", ")
    }
}

fn main() {
    let article = Article {
        title: String::from("Belajar Trait Bound"),
        author: String::from("Rina"),
        word_count: 640,
    };
    let tweet = Tweet {
        user: String::from("budi"),
        body: String::from("where clause bikin signature rapi"),
    };

    println!("=== Trait sebagai parameter ===");
    println!("  {} menulis: {}", tweet.author(), tweet.summarize());

    println!("=== where clause dengan dua tipe ===");
    println!("  {}", combine(article, 5));
    println!("  {}", combine(tweet, 3.5));

    println!("=== Multiple bounds ===");
    println!("  hasil akhir: {}", largest(&[12, 45, 7, 45, 31]));

    println!("=== Bound pada method ===");
    let names = Container {
        items: vec![String::from("ani"), String::from("candra")],
    };
    println!("  isi: {}", names.show_all());

    println!("=== impl Trait di posisi return ===");
    let greet = make_greeter("Selamat pagi");
    println!("  {}", greet("Dewi"));
}
