// Lesson advanced_traits: Trait Lanjutan
//
// Apa yang dipelajari:
// - Associated type dan associated const
// - Supertrait (trait yang mewajibkan trait lain)
// - Operator overloading dengan std::ops::Add
// - Generic Associated Type (GAT) sederhana
//
// Output yang diharapkan: perhitungan titik, buffer, dan data yang dipinjam
// lewat GAT, semuanya tanpa panic.

use std::fmt;
use std::ops::Add;

// Associated type: implementor memilih tipe Item sendiri.
trait Container {
    type Item;

    fn get(&self, index: usize) -> Option<&Self::Item>;
    fn len(&self) -> usize;

    fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

impl<T> Container for Vec<T> {
    type Item = T;

    fn get(&self, index: usize) -> Option<&T> {
        self.as_slice().get(index)
    }

    fn len(&self) -> usize {
        self.as_slice().len()
    }
}

// Associated const: kapasitas ditentukan per tipe, bukan per instance.
trait Buffer {
    const CAPACITY: usize;

    fn capacity(&self) -> usize {
        Self::CAPACITY
    }
}

struct TinyBuffer;
struct WideBuffer;

impl Buffer for TinyBuffer {
    const CAPACITY: usize = 16;
}

impl Buffer for WideBuffer {
    const CAPACITY: usize = 4096;
}

// Supertrait: Named hanya bisa diimplementasikan oleh tipe yang juga Display.
trait Named: fmt::Display {
    fn short_name(&self) -> String;
}

struct User {
    name: String,
    level: u8,
}

impl fmt::Display for User {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} (level {})", self.name, self.level)
    }
}

impl Named for User {
    fn short_name(&self) -> String {
        self.name.chars().take(3).collect::<String>().to_uppercase()
    }
}

fn show_named(item: &impl Named) {
    println!("  {} -> singkatan {}", item, item.short_name());
}

// Operator overloading: implement Add untuk tipe sendiri.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Point {
    x: i32,
    y: i32,
}

impl Add for Point {
    type Output = Point;

    fn add(self, other: Point) -> Point {
        Point {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }
}

// GAT: associated type yang punya parameter lifetime sendiri.
trait Lender {
    type Item<'a>
    where
        Self: 'a;

    fn lend<'a>(&'a self) -> Self::Item<'a>;
}

impl Lender for String {
    type Item<'a> = &'a str;

    fn lend<'a>(&'a self) -> &'a str {
        self.as_str()
    }
}

fn main() {
    println!("=== associated type ===");
    let numbers = vec![10, 20, 30];
    println!(
        "  len = {}, empty = {}",
        Container::len(&numbers),
        Container::is_empty(&numbers)
    );
    if let Some(value) = Container::get(&numbers, 1) {
        println!("  index 1 = {value}");
    }
    let empty: Vec<u8> = Vec::new();
    println!("  empty.is_empty() = {}", Container::is_empty(&empty));

    println!("=== associated const ===");
    let tiny = TinyBuffer;
    let wide = WideBuffer;
    println!("  TinyBuffer::CAPACITY = {}", TinyBuffer::CAPACITY);
    println!("  tiny.capacity()      = {}", tiny.capacity());
    println!("  wide.capacity()      = {}", wide.capacity());

    println!("=== supertrait ===");
    let user = User {
        name: String::from("Banggibima"),
        level: 7,
    };
    show_named(&user);

    println!("=== operator overloading Add ===");
    let a = Point { x: 1, y: 2 };
    let b = Point { x: 3, y: 4 };
    println!("  {:?} + {:?} = {:?}", a, b, a + b);

    println!("=== GAT sederhana ===");
    let owner = String::from("dipinjam lewat GAT");
    let borrowed: &str = owner.lend();
    println!("  dari String: {borrowed}");

    println!("=== selesai ===");
}
