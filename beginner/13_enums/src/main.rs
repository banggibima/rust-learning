// Lesson enums: Enum
//
// Apa yang dipelajari:
// - Variant enum yang membawa data (struct-like dan tuple-like)
// - `impl` pada enum dan match untuk mengakses data variant
// - Enum `Option<T>` sebagai pengganti null yang aman
//
// Output yang diharapkan:
// Lingkaran -> luas 12.57
// Persegi -> luas 12.00
// Segitiga -> luas 6.00
// Utara kebalikannya Selatan
// genap pertama = 8
// kosong.unwrap_or(0) = 0

#[derive(Debug)]
enum Shape {
    Circle { radius: f64 },
    Rectangle { width: f64, height: f64 },
    Triangle(f64, f64),
}

impl Shape {
    fn area(&self) -> f64 {
        match self {
            Shape::Circle { radius } => std::f64::consts::PI * radius * radius,
            Shape::Rectangle { width, height } => width * height,
            Shape::Triangle(base, height) => 0.5 * base * height,
        }
    }

    fn nama(&self) -> &'static str {
        match self {
            Shape::Circle { .. } => "Lingkaran",
            Shape::Rectangle { .. } => "Persegi",
            Shape::Triangle(..) => "Segitiga",
        }
    }
}

#[derive(Debug)]
enum Arah {
    Utara,
    Selatan,
    Timur,
    Barat,
}

impl Arah {
    fn kebalikan(&self) -> Arah {
        match self {
            Arah::Utara => Arah::Selatan,
            Arah::Selatan => Arah::Utara,
            Arah::Timur => Arah::Barat,
            Arah::Barat => Arah::Timur,
        }
    }
}

fn cari_genap(data: &[i32]) -> Option<i32> {
    data.iter().copied().find(|n| n % 2 == 0)
}

fn main() {
    println!("=== Enum dengan Data ===");

    let shapes = vec![
        Shape::Circle { radius: 2.0 },
        Shape::Rectangle {
            width: 3.0,
            height: 4.0,
        },
        Shape::Triangle(6.0, 2.0),
    ];
    for s in &shapes {
        println!("{} -> luas {:.2}", s.nama(), s.area());
    }

    println!("=== Enum Sederhana + impl ===");

    let a = Arah::Utara;
    println!("{a:?} kebalikannya {:?}", a.kebalikan());

    println!("=== Option ===");

    let angka = [1, 3, 5, 8, 9];
    match cari_genap(&angka) {
        Some(n) => println!("genap pertama = {n}"),
        None => println!("tidak ada genap"),
    }

    let kosong: Option<i32> = None;
    // Sengaja mendemokan `unwrap_or` pada nilai None yang literal.
    #[allow(clippy::unnecessary_literal_unwrap)]
    let nilai_default = kosong.unwrap_or(0);
    println!("kosong.unwrap_or(0) = {nilai_default}");

    println!("=== Selesai ===");
}
