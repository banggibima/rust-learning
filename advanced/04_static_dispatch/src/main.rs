// Lesson static_dispatch: Static Dispatch
//
// Apa yang dipelajari:
// - Generic + trait bound: monomorphization saat compile time
// - impl Trait di posisi argumen sebagai gula untuk generics
// - Zero-cost abstraction: tidak ada vtable pada pemanggilan generic
// - Perbandingan ukuran dan biaya ringan antara static dan dynamic dispatch
//
// Output yang diharapkan: hasil perhitungan sama untuk ketiga gaya,
// dengan informasi ukuran dan waktu eksekusi yang wajar.

use std::hint::black_box;
use std::time::Instant;

trait Area {
    fn area(&self) -> f64;
}

#[derive(Clone, Copy)]
struct Square {
    side: f64,
}

#[derive(Clone, Copy)]
struct Circle {
    radius: f64,
}

impl Area for Square {
    fn area(&self) -> f64 {
        self.side * self.side
    }
}

impl Area for Circle {
    fn area(&self) -> f64 {
        std::f64::consts::PI * self.radius * self.radius
    }
}

// Generic: compiler membuat salinan fungsi khusus untuk setiap T.
fn sum_area_generic<T: Area>(items: &[T]) -> f64 {
    items.iter().map(Area::area).sum()
}

// impl Trait di argumen: secara praktis sama dengan generic.
fn sum_area_impl(items: &[impl Area]) -> f64 {
    items.iter().map(Area::area).sum()
}

// Dynamic dispatch: satu fungsi, pemanggilan lewat vtable.
fn sum_area_dyn(items: &[&dyn Area]) -> f64 {
    items.iter().map(|item| item.area()).sum()
}

fn type_name_of<T>(_: &T) -> &'static str {
    std::any::type_name::<T>()
}

fn main() {
    println!("=== generic vs impl Trait ===");
    let squares = vec![
        Square { side: 2.0 },
        Square { side: 3.0 },
        Square { side: 4.0 },
    ];
    let circles = vec![Circle { radius: 1.0 }, Circle { radius: 2.5 }];

    println!(
        "  total persegi (generic) = {:.3}",
        sum_area_generic(&squares)
    );
    println!("  total lingkaran (impl)  = {:.3}", sum_area_impl(&circles));

    println!("=== monomorphization ===");
    println!("  T untuk squares = {}", type_name_of(&squares));
    println!("  T untuk circles = {}", type_name_of(&circles));
    println!("  Setiap T menghasilkan salinan fungsi sendiri di binary.");

    println!("=== static vs dynamic dispatch ===");
    let area_refs: Vec<&dyn Area> = vec![&squares[0], &squares[1], &squares[2]];
    println!("  total lewat dyn = {:.3}", sum_area_dyn(&area_refs));

    println!("=== ukuran tipe ===");
    println!(
        "  size_of::<Square>()   = {}",
        std::mem::size_of::<Square>()
    );
    println!(
        "  size_of::<Circle>()   = {}",
        std::mem::size_of::<Circle>()
    );
    println!(
        "  size_of::<&dyn Area>() = {}",
        std::mem::size_of::<&dyn Area>()
    );
    println!("  &dyn Area menyimpan pointer data + pointer vtable.");

    println!("=== zero-cost abstraction (pengukuran ringan) ===");
    let many_squares: Vec<Square> = (0..100_000)
        .map(|i| Square {
            side: (i % 97) as f64 * 0.01,
        })
        .collect();
    let many_refs: Vec<&dyn Area> = many_squares.iter().map(|s| s as &dyn Area).collect();

    let start = Instant::now();
    let mut total = 0.0;
    for _ in 0..10 {
        total += black_box(sum_area_generic(black_box(&many_squares)));
    }
    let static_time = start.elapsed();

    let start = Instant::now();
    let mut dyn_total = 0.0;
    for _ in 0..10 {
        dyn_total += black_box(sum_area_dyn(black_box(&many_refs)));
    }
    let dyn_time = start.elapsed();

    println!("  generic: {:?} (total {:.2})", static_time, total);
    println!("  dyn    : {:?} (total {:.2})", dyn_time, dyn_total);
    println!("  Angka waktu hanya indikasi; optimisasi compiler bisa berbeda.");

    println!("=== kesimpulan ===");
    println!("  Generic/impl Trait: tanpa vtable, bisa inline, kode membesar.");
    println!("  dyn Trait         : satu implementasi, fleksibel, sedikit overhead.");
    println!("=== selesai ===");
}
