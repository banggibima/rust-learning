// Lesson trait_objects: Trait Objects
//
// Apa yang dipelajari:
// - dyn Trait dan Box<dyn Trait>
// - Menyimpan banyak tipe berbeda dalam Vec<Box<dyn Trait>>
// - Method default pada trait object
// - Object safety: kapan sebuah trait boleh dijadikan dyn
//
// Output yang diharapkan: daftar bentuk dengan luas dan total luas,
// dihitung lewat dynamic dispatch tanpa panic.

use std::any::Any;

// Semua method di trait ini object safe: receiver &self, tanpa generic,
// dan tidak mengembalikan Self.
trait Shape {
    fn name(&self) -> &str;
    fn area(&self) -> f64;

    // Method default tetap object safe.
    fn describe(&self) -> String {
        format!("{:<10} luas = {:>7.2}", self.name(), self.area())
    }

    // Method dengan `where Self: Sized` tidak dipanggil lewat dyn.
    fn kind(&self) -> &'static str
    where
        Self: Sized,
    {
        "bentuk konkret"
    }

    // Menyediakan akses ke tipe konkret untuk downcast.
    fn as_any(&self) -> &dyn Any;
}

struct Circle {
    radius: f64,
}

struct Rectangle {
    width: f64,
    height: f64,
}

struct Triangle {
    base: f64,
    height: f64,
}

impl Shape for Circle {
    fn name(&self) -> &str {
        "lingkaran"
    }

    fn area(&self) -> f64 {
        std::f64::consts::PI * self.radius * self.radius
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

impl Shape for Rectangle {
    fn name(&self) -> &str {
        "persegi"
    }

    fn area(&self) -> f64 {
        self.width * self.height
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

impl Shape for Triangle {
    fn name(&self) -> &str {
        "segitiga"
    }

    fn area(&self) -> f64 {
        0.5 * self.base * self.height
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

// Menerima trait object lewat referensi: tidak mengambil ownership.
fn print_shape(shape: &dyn Shape) {
    println!("  {}", shape.describe());
}

// Menerima Vec trait object: heterogen, masing-masing bisa tipe berbeda.
fn total_area(shapes: &[Box<dyn Shape>]) -> f64 {
    shapes.iter().map(|s| s.area()).sum()
}

// Catatan object safety:
// - `fn generic<T>(&self)` TIDAK object safe karena ukuran vtable
//   tidak bisa ditentukan untuk semua T.
// - `fn clone(&self) -> Self` TIDAK object safe karena Self tidak berukuran
//   tetap di balik dyn.
// - Trait dengan associated const juga tidak object safe.
// Trait seperti itu tetap bisa dipakai lewat generics (static dispatch).
fn main() {
    println!("=== Box<dyn Shape> heterogen ===");
    let shapes: Vec<Box<dyn Shape>> = vec![
        Box::new(Circle { radius: 2.0 }),
        Box::new(Rectangle {
            width: 3.0,
            height: 4.0,
        }),
        Box::new(Triangle {
            base: 6.0,
            height: 5.0,
        }),
    ];

    for shape in &shapes {
        print_shape(shape.as_ref());
    }

    println!("=== total luas lewat dyn ===");
    println!("  total = {:.2}", total_area(&shapes));

    println!("=== method dengan Self: Sized ===");
    let circle = Circle { radius: 1.5 };
    println!("  kind circle = {}", circle.kind());

    println!("=== downcast ke tipe konkret ===");
    for shape in &shapes {
        if let Some(rect) = shape.as_any().downcast_ref::<Rectangle>() {
            println!("  menemukan persegi {} x {}", rect.width, rect.height);
        }
    }

    println!("=== urutkan berdasarkan luas ===");
    let mut sorted: Vec<&Box<dyn Shape>> = shapes.iter().collect();
    sorted.sort_by(|a, b| a.area().total_cmp(&b.area()));
    for shape in sorted {
        println!("  {:<10} {:>6.2}", shape.name(), shape.area());
    }

    println!("=== ukuran pointer ===");
    println!(
        "  size_of::<&dyn Shape>() = {}",
        std::mem::size_of::<&dyn Shape>()
    );
    println!(
        "  size_of::<Box<dyn Shape>>() = {}",
        std::mem::size_of::<Box<dyn Shape>>()
    );

    println!("=== selesai ===");
}
