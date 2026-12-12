// Lesson procedural_macros: Procedural Macros
//
// Apa yang dipelajari:
// - Tiga jenis proc-macro: derive, attribute, dan function-like
// - Kenapa proc-macro TIDAK bisa didefinisikan di crate binary yang sama
// - Cara `syn` (parse token) dan `quote` (rakit token) bekerja di baliknya
// - Perbandingan proc-macro nyata dengan padanan `macro_rules!`
//
// Output yang diharapkan: struct ter-derive, fungsi ter-log, dan nama tipe
// dari function-like macro semuanya berjalan tanpa panic.
//
// Proc-macro nyata ada di crate pendukung `derive_macros/` (lihat
// `derive_macros/src/lib.rs`). Crate binary ini memakainya lewat `use`.

use derive_macros::{Describe, logged, name_of};

// 1) DERIVE macro: `#[derive(Describe)]` menghasilkan method `describe`.
//    Nama tipe dan field dibaca dari AST saat kompilasi.
#[derive(Describe)]
struct Robot {
    id: u32,
    model: String,
}

#[derive(Describe)]
struct Human {
    nama: String,
    umur: u8,
}

// 2) ATTRIBUTE macro: `#[logged]` membungkus badan fungsi dengan log
//    masuk/keluar tanpa mengubah signature maupun isi aslinya.
#[logged]
fn hitung(a: i32, b: i32) -> i32 {
    a * b + 1
}

// Padanan manual dengan `macro_rules!` untuk dibandingkan dengan derive.
// Cocok untuk pola field sederhana, tetapi hanya mencocokkan token, bukan AST.
macro_rules! impl_summary {
    ($type:ty { $( $field:ident ),* $(,)? }) => {
        impl $type {
            fn summary(&self) -> String {
                let parts: Vec<String> = vec![
                    $( format!("{}={:?}", stringify!($field), self.$field), )*
                ];
                parts.join(", ")
            }
        }
    };
}

struct Config {
    host: String,
    port: u16,
    debug: bool,
}

impl_summary!(Config { host, port, debug });

fn main() {
    // 3) FUNCTION-LIKE macro: `name_of!` mengubah identifier menjadi string.
    println!("=== function-like (name_of!) ===");
    println!("  name_of!(Robot)  = {}", name_of!(Robot));
    println!("  name_of!(Config) = {}", name_of!(Config));

    println!("=== derive (Describe) ===");
    let robot = Robot {
        id: 7,
        model: String::from("RX-78"),
    };
    println!("  {}", robot.describe());

    let human = Human {
        nama: String::from("Bima"),
        umur: 30,
    };
    println!("  {}", human.describe());

    println!("=== attribute (logged) ===");
    let hasil = hitung(21, 2);
    println!("  hasil akhir: {hasil}");

    println!("=== padanan macro_rules! (impl_summary) ===");
    let config = Config {
        host: String::from("localhost"),
        port: 8080,
        debug: true,
    };
    println!("  {}", config.summary());

    println!("=== kenapa proc-macro butuh crate sendiri ===");
    println!("  Proc-macro berjalan saat kompilasi dan menghasilkan token.");
    println!("  Compiler perlu memuatnya sebagai plugin sebelum crate ini");
    println!("  selesai dikompilasi, sehingga tidak bisa satu crate.");
    println!("  Struktur minimal crate proc-macro (lihat derive_macros/Cargo.toml):");
    println!("    [package]");
    println!("    name = \"derive_macros\"");
    println!("    [lib]");
    println!("    proc-macro = true");
    println!("    [dependencies]");
    println!("    syn = {{ version = \"2\", features = [\"full\"] }}");
    println!("    quote = \"1\"");
    println!("    proc-macro2 = \"1\"");
    println!("  lib.rs:");
    println!("    #[proc_macro_derive(Describe)]");
    println!("    pub fn derive_describe(input: TokenStream) -> TokenStream {{ ... }}");
    println!("    #[proc_macro_attribute]");
    println!("    pub fn logged(attr: TokenStream, item: TokenStream) -> TokenStream {{ ... }}");
    println!("    #[proc_macro]");
    println!("    pub fn name_of(input: TokenStream) -> TokenStream {{ ... }}");

    println!("=== selesai ===");
}
