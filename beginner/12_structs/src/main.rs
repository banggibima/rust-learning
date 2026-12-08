// Lesson structs: Struct
//
// Apa yang dipelajari:
// - Named struct, tuple struct, dan unit struct
// - `impl` dengan method (&self, &mut self) dan associated function
// - Struct update syntax dengan `..`
//
// Output yang diharapkan:
// a = Titik { x: 3.0, y: 4.0 }, b = Titik { x: 0.0, y: 0.0 }
// jarak a ke b = 5.00
// c setelah geser = Titik { x: 2.0, y: -1.0 }
// merah = Warna(255, 0, 0), hex = #FF0000
// salinan = Titik { x: 9.0, y: 2.0 }

#[derive(Debug, Clone, Copy, PartialEq)]
struct Titik {
    x: f64,
    y: f64,
}

#[derive(Debug)]
struct Warna(u8, u8, u8);

struct Penanda;

impl Titik {
    // Associated function: tidak punya `self`.
    fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    fn origin() -> Self {
        Self { x: 0.0, y: 0.0 }
    }

    // Method: meminjam `self` secara immutable.
    fn jarak_ke(&self, lain: &Titik) -> f64 {
        ((self.x - lain.x).powi(2) + (self.y - lain.y).powi(2)).sqrt()
    }

    // Method: meminjam `self` secara mutable.
    fn geser(&mut self, dx: f64, dy: f64) {
        self.x += dx;
        self.y += dy;
    }
}

impl Warna {
    fn hex(&self) -> String {
        format!("#{:02X}{:02X}{:02X}", self.0, self.1, self.2)
    }
}

fn main() {
    println!("=== Named Struct ===");

    let a = Titik::new(3.0, 4.0);
    let b = Titik { x: 0.0, y: 0.0 };
    println!("a = {a:?}, b = {b:?}");
    println!("jarak a ke b = {:.2}", a.jarak_ke(&b));

    println!("=== Method &mut self ===");

    let mut c = Titik::origin();
    c.geser(2.0, -1.0);
    println!("c setelah geser = {c:?}");

    println!("=== Tuple Struct ===");

    let merah = Warna(255, 0, 0);
    println!("merah = {:?}, hex = {}", merah, merah.hex());
    println!("komponen hijau = {}", merah.1);

    println!("=== Unit Struct ===");

    let _penanda = Penanda;
    println!("unit struct tidak punya field, berguna sebagai marker");

    println!("=== Struct Update Syntax ===");

    let dasar = Titik { x: 1.0, y: 2.0 };
    let salinan = Titik { x: 9.0, ..dasar };
    println!("dasar = {dasar:?}, salinan = {salinan:?}");

    println!("=== Selesai ===");
}
