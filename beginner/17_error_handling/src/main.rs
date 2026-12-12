// Lesson error_handling: Error Handling
//
// Apa yang dipelajari:
// - Perbedaan `panic!` (fatal) dan `Result` (bisa ditangani)
// - Operator `?` untuk propagasi error
// - Custom error enum dengan Display + std::error::Error
// - `unwrap_or`, `unwrap_or_else`, dan `expect`
//
// Output yang diharapkan:
// hitung(2) = 7.07
// hitung(0) -> error: tidak bisa membagi dengan nol
// hitung(-5) -> error: input negatif: -20
// hitung(abc) -> error: gagal parse: invalid digit found in string
// unwrap_or = -1

use std::error::Error;
use std::fmt;
use std::num::ParseIntError;

#[derive(Debug)]
enum MathError {
    DivideByZero,
    NegativeInput(i32),
    Parse(ParseIntError),
}

impl fmt::Display for MathError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MathError::DivideByZero => write!(f, "tidak bisa membagi dengan nol"),
            MathError::NegativeInput(n) => write!(f, "input negatif: {n}"),
            MathError::Parse(e) => write!(f, "gagal parse: {e}"),
        }
    }
}

impl Error for MathError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            MathError::Parse(e) => Some(e),
            _ => None,
        }
    }
}

impl From<ParseIntError> for MathError {
    fn from(e: ParseIntError) -> Self {
        MathError::Parse(e)
    }
}

fn divide(a: i32, b: i32) -> Result<i32, MathError> {
    match b {
        0 => Err(MathError::DivideByZero),
        _ => Ok(a / b),
    }
}

fn hitung(teks: &str) -> Result<f64, MathError> {
    let a: i32 = teks.parse()?; // ? mengubah ParseIntError via From
    let b = divide(100, a)?; // ? langsung mengembalikan MathError
    if b < 0 {
        return Err(MathError::NegativeInput(b)); // error custom
    }
    Ok((b as f64).sqrt())
}

fn main() {
    println!("=== panic vs Result ===");
    // panic! menghentikan program; Result memaksa pemanggil menangani error.
    // Demo ini tidak memanggil panic agar program tetap selesai normal.
    println!("panic = berhenti total, Result = error yang bisa ditangani");
    println!("=== Result dan operator ? ===");
    for input in ["2", "0", "-5", "abc"] {
        match hitung(input) {
            Ok(v) => println!("hitung({input}) = {v:.2}"),
            Err(e) => println!("hitung({input}) -> error: {e}"),
        }
    }
    println!("=== Display dan Error trait ===");
    let err = MathError::DivideByZero;
    println!("display = {err}, debug = {err:?}");
    let wrapped = MathError::from("x".parse::<i32>().unwrap_err());
    println!("punya source? {}", wrapped.source().is_some());

    println!("=== unwrap_or, unwrap_or_else, expect ===");
    let hasil: Result<i32, MathError> = Err(MathError::DivideByZero);
    // Sengaja mendemokan `unwrap_or` pada nilai Err yang literal.
    #[allow(clippy::unnecessary_literal_unwrap)]
    let nilai_default = hasil.unwrap_or(-1);
    println!("unwrap_or = {nilai_default}");
    let hasil2: Result<i32, MathError> = Err(MathError::DivideByZero);
    #[allow(clippy::unnecessary_literal_unwrap)]
    let cadangan = hasil2.unwrap_or_else(|e| {
        println!("  fallback karena: {e}");
        0
    });
    println!("unwrap_or_else = {cadangan}");

    // expect dipakai hanya jika yakin Ok; akan panic kalau Err.
    let ok: Result<i32, MathError> = Ok(7);
    #[allow(clippy::unnecessary_literal_unwrap)]
    let nilai = ok.expect("seharusnya Ok");
    println!("expect = {nilai}");
    println!("=== Selesai ===");
}
