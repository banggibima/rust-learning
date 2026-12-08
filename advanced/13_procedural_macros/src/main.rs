// Lesson procedural_macros: Procedural Macros
//
// Apa yang dipelajari:
// - Tiga jenis proc-macro: derive, attribute, dan function-like
// - Kenapa proc-macro TIDAK bisa didefinisikan di binary crate yang sama
// - Demonstrasi padanan perilakunya memakai macro_rules!
// - Struktur crate proc-macro (lihat komentar di bagian bawah)
//
// Output yang diharapkan: pembuatan struct, derive-like, attribute-like,
// dan function-like semuanya berjalan tanpa panic.

// Prod-macro crate terpisah menghasilkan kode saat kompilasi. Di sini kita
// meniru efeknya dengan macro_rules! yang di-expand di crate ini.

// 1) Padanan DERIVE macro: menghasilkan impl trait untuk tipe target.
trait Greeter {
    fn greet(&self) -> String;
}

macro_rules! impl_greeter {
    ($type:ty, $greeting:expr) => {
        impl Greeter for $type {
            fn greet(&self) -> String {
                format!("{}, {}", $greeting, stringify!($type))
            }
        }
    };
}

struct Robot;
struct Human;

impl_greeter!(Robot, "Halo dari mesin");
impl_greeter!(Human, "Halo dari manusia");

// 2) Padanan FUNCTION-LIKE macro: menerima token dan menghasilkan ekspresi.
macro_rules! make_pair {
    ($left:expr, $right:expr) => {
        (String::from($left), String::from($right))
    };
}

// 3) Padanan ATTRIBUTE macro: membungkus ekspresi dengan logging.
// Attribute proc-macro asli ditulis #[logged] di atas fn/struct; efek
// logging-nya kita tiru dengan macro yang menerima blok ekspresi.
macro_rules! logged {
    ($label:expr, $body:expr) => {{
        println!("  [masuk] {}", $label);
        let result = $body;
        println!("  [keluar] {} -> {}", $label, result);
        result
    }};
}

// 4) Derive-like dengan banyak field: menghasilkan method ringkasan.
trait Summary {
    fn summary(&self) -> String;
}

macro_rules! impl_summary {
    ($type:ty { $( $field:ident ),* $(,)? }) => {
        impl Summary for $type {
            fn summary(&self) -> String {
                let mut parts: Vec<String> = Vec::new();
                $(
                    parts.push(format!("{}={}", stringify!($field), self.$field));
                )*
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
    println!("=== function-like (make_pair) ===");
    let (left, right) = make_pair!("kunci", "nilai");
    println!("  left  = {left}");
    println!("  right = {right}");

    println!("=== derive-like (impl_greeter) ===");
    println!("  Robot: {}", Robot.greet());
    println!("  Human: {}", Human.greet());

    println!("=== attribute-like (logged) ===");
    let doubled = logged!("hitung 21 * 2", 21 * 2);
    println!("  hasil akhir: {doubled}");

    println!("=== derive-like dengan field (impl_summary) ===");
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
    println!("  Struktur minimal crate proc-macro:");
    println!("    [package]");
    println!("    name = \"my_macros\"");
    println!("    [lib]");
    println!("    proc-macro = true");
    println!("    [dependencies]");
    println!("    syn = \"2\"");
    println!("    quote = \"1\"");
    println!("    proc-macro2 = \"1\"");
    println!("  lib.rs:");
    println!("    use proc_macro::TokenStream;");
    println!("    #[proc_macro_derive(MyDerive)]");
    println!("    pub fn derive_my(input: TokenStream) -> TokenStream {{ ... }}");
    println!("    #[proc_macro_attribute]");
    println!("    pub fn my_attr(attr: TokenStream, item: TokenStream) -> TokenStream {{ ... }}");
    println!("    #[proc_macro]");
    println!("    pub fn my_macro(input: TokenStream) -> TokenStream {{ ... }}");

    println!("=== selesai ===");
}
