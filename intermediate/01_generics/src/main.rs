// Lesson generics: Generics — Fungsi, Struct, dan Trait Bound Dasar
//
// Apa yang dipelajari:
// - Fungsi generic dengan parameter tipe `T`
// - Struct generic dengan dua parameter tipe berbeda
// - Trait bound dasar agar operasi di dalam fungsi generic legal
// - Method generic pada blok `impl`
//
// Output yang diharapkan:
// - Angka dan kata terbesar dari dua kumpulan data
// - Pasangan key-value yang bisa ditukar urutannya
// - Tumpukan (stack) generic yang bisa menampung tipe apa pun

#[derive(Debug, Clone, Copy)]
struct Pair<T, U> {
    first: T,
    second: U,
}

impl<T, U> Pair<T, U> {
    fn new(first: T, second: U) -> Self {
        Self { first, second }
    }

    /// Menukar posisi dua nilai; tipe hasil ikut bertukar.
    fn swap(self) -> Pair<U, T> {
        Pair::new(self.second, self.first)
    }
}

#[derive(Debug)]
struct Stack<T> {
    items: Vec<T>,
}

impl<T> Stack<T> {
    fn new() -> Self {
        Self { items: Vec::new() }
    }

    fn push(&mut self, item: T) {
        self.items.push(item);
    }

    fn pop(&mut self) -> Option<T> {
        self.items.pop()
    }

    fn len(&self) -> usize {
        self.items.len()
    }
}

/// `T: PartialOrd + Copy` adalah trait bound: tanpa itu `>` dan `*item` tidak legal.
fn largest<T: PartialOrd + Copy>(list: &[T]) -> T {
    let mut max = list[0];
    for &item in list {
        if item > max {
            max = item;
        }
    }
    max
}

/// Beberapa parameter tipe sekaligus: kunci dan nilai boleh berbeda tipe.
fn zip_pair<A, B>(a: A, b: B) -> (A, B) {
    (a, b)
}

fn main() {
    println!("=== Fungsi generic ===");
    let numbers = [34, 7, 91, 12];
    let words = ["pear", "apple", "zebra"];
    println!("angka terbesar: {}", largest(&numbers));
    println!("kata terbesar: {}", largest(&words));

    println!("=== Struct generic dua parameter ===");
    let pair = Pair::new("umur", 21);
    println!("pair awal: {pair:?}");
    let swapped = pair.swap();
    println!("setelah swap: {swapped:?}");

    println!("=== Tuple generic dari zip_pair ===");
    let (label, value) = zip_pair("skor", 99.5);
    println!("{label} = {value}");

    println!("=== Stack generic ===");
    let mut stack: Stack<&str> = Stack::new();
    stack.push("pertama");
    stack.push("kedua");
    println!("panjang stack: {}", stack.len());
    while let Some(item) = stack.pop() {
        println!("pop -> {item}");
    }
    println!("stack kosong? {}", stack.len() == 0);

    println!("=== Stack dengan tipe lain ===");
    let mut scores: Stack<i32> = Stack::new();
    for score in [10, 20, 30] {
        scores.push(score);
    }
    println!("total elemen: {}", scores.len());
    println!("nilai teratas: {:?}", scores.pop());
}
