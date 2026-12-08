// Lesson modules: Modules
//
// Apa yang dipelajari:
// - Modul inline dengan `mod`
// - Modul bersarang dan visibility `pub`
// - `use` untuk mempersingkat path, serta `super` dan `self`
// - Bagaimana modul berbasis file ditemukan
//
// Output yang diharapkan:
// math::double(10) = 20
// math::ops::add(3, 4) = 10
// add(5, 6) = 16
// stats::max([3, 9, 2]) = Some(9)
// dari app: double(21) = 42

mod math {
    // `pub` membuat item bisa diakses dari luar modul.
    pub fn double(x: i32) -> i32 {
        x * 2
    }

    // Modul bersarang.
    pub mod ops {
        // `super` merujuk ke modul induk (math).
        pub fn add(a: i32, b: i32) -> i32 {
            super::double(a) + b
        }

        pub fn sub(a: i32, b: i32) -> i32 {
            a - b
        }
    }

    pub mod stats {
        // `self` merujuk ke modul saat ini (stats).
        pub fn max(data: &[i32]) -> Option<i32> {
            // Pastikan data tidak kosong lewat helper di modul `stats` ini.
            self::first(data)?;
            data.iter().copied().max()
        }

        pub fn first(data: &[i32]) -> Option<&i32> {
            data.first()
        }
    }
}

use math::ops::{add, sub};
use math::stats;

mod app {
    use crate::math; // path absolut dari crate root

    pub fn run() {
        println!("dari app: double(21) = {}", math::double(21));
    }
}

fn main() {
    println!("=== Modul Inline ===");

    println!("math::double(10) = {}", math::double(10));
    println!("math::ops::add(3, 4) = {}", math::ops::add(3, 4));

    println!("=== use dan Path ===");

    println!("add(5, 6) = {}", add(5, 6)); // via use
    println!("sub(9, 4) = {}", sub(9, 4));
    println!("stats::max([3, 9, 2]) = {:?}", stats::max(&[3, 9, 2]));

    println!("=== super dan self ===");

    // add memakai super::double: add(3, 4) = double(3) + 4 = 10
    println!("add(3, 4) memakai super::double = {}", add(3, 4));
    println!("stats::first([7, 8]) = {:?}", stats::first(&[7, 8]));

    println!("=== Modul Lain di Crate ===");

    app::run();

    println!("=== File Module ===");

    // `mod foo;` (tanpa body) akan mencari `src/foo.rs` atau `src/foo/mod.rs`.
    // Contoh struktur:
    //   src/main.rs         -> mod util;
    //   src/util.rs         -> pub fn bersihkan() {}
    //   src/util/math.rs    -> mod math; (nested otomatis)
    println!("lihat komentar untuk struktur file module");

    println!("=== Selesai ===");
}
