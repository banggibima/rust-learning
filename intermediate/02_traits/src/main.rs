// Lesson traits: Trait, Implementasi, Default Method, dan Trait sebagai Parameter
//
// Apa yang dipelajari:
// - Mendefinisikan trait dengan method wajib dan default method
// - Mengimplementasikan trait untuk beberapa tipe berbeda
// - Memakai trait sebagai parameter (`&impl Trait` dan `&dyn Trait`)
// - Memanggil method default yang dibangun di atas method wajib
//
// Output yang diharapkan:
// - Deskripsi tiap bangun datar beserta luas dan kelilingnya
// - Perbandingan luas antar bangun datar
// - Total luas dari kumpulan trait object

use std::f64::consts::PI;

trait Shape {
    fn name(&self) -> &str;
    fn area(&self) -> f64;
    fn perimeter(&self) -> f64;

    /// Default method: cukup memakai method wajib milik trait yang sama.
    fn describe(&self) -> String {
        format!(
            "{}: luas {:.2}, keliling {:.2}",
            self.name(),
            self.area(),
            self.perimeter()
        )
    }

    /// Menerima `&dyn Shape` agar trait tetap bisa dipakai sebagai trait object.
    fn is_larger_than(&self, other: &dyn Shape) -> bool {
        self.area() > other.area()
    }
}

struct Circle {
    radius: f64,
}

struct Rectangle {
    width: f64,
    height: f64,
}

struct Square {
    side: f64,
}

impl Shape for Circle {
    fn name(&self) -> &str {
        "lingkaran"
    }

    fn area(&self) -> f64 {
        PI * self.radius * self.radius
    }

    fn perimeter(&self) -> f64 {
        2.0 * PI * self.radius
    }
}

impl Shape for Rectangle {
    fn name(&self) -> &str {
        "persegi panjang"
    }

    fn area(&self) -> f64 {
        self.width * self.height
    }

    fn perimeter(&self) -> f64 {
        2.0 * (self.width + self.height)
    }
}

impl Shape for Square {
    fn name(&self) -> &str {
        "persegi"
    }

    fn area(&self) -> f64 {
        self.side * self.side
    }

    fn perimeter(&self) -> f64 {
        4.0 * self.side
    }

    /// Override default method untuk menambahkan informasi khusus.
    fn describe(&self) -> String {
        format!("{} (semua sisi sama): luas {:.2}", self.name(), self.area())
    }
}

/// Trait sebagai parameter: menerima tipe apa pun yang mengimplementasikan `Shape`.
fn print_shape(shape: &impl Shape) {
    println!("  {}", shape.describe());
}

fn total_area(shapes: &[&dyn Shape]) -> f64 {
    shapes.iter().map(|shape| shape.area()).sum()
}

fn main() {
    let circle = Circle { radius: 2.0 };
    let rectangle = Rectangle {
        width: 3.0,
        height: 4.0,
    };
    let square = Square { side: 3.0 };

    println!("=== Trait sebagai parameter (impl Trait) ===");
    print_shape(&circle);
    print_shape(&rectangle);
    print_shape(&square);

    println!("=== Perbandingan memakai method default ===");
    let small_circle = Circle { radius: 1.0 };
    let lebih_besar = circle.is_larger_than(&small_circle);
    println!("  lingkaran r=2 > r=1? {lebih_besar}");

    println!("=== Kumpulan trait object (&dyn Shape) ===");
    let shapes: Vec<&dyn Shape> = vec![&circle, &rectangle, &square];
    for shape in &shapes {
        println!("  {} = {:.2}", shape.name(), shape.area());
    }
    println!("  total luas semua bangun: {:.2}", total_area(&shapes));
}
