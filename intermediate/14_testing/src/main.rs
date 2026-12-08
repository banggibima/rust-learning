// Lesson testing: Unit Test, assert!, #[should_panic], dan Dokumentasi
//
// Apa yang dipelajari:
// - Menulis unit test di dalam modul `#[cfg(test)]` dengan `#[test]`
// - Memakai `assert!`, `assert_eq!`, dan `assert_ne!`
// - Menguji kondisi panik memakai `#[should_panic(expected = "...")]`
// - Mendokumentasikan fungsi sekaligus mengaitkannya dengan test
//
// Output yang diharapkan:
// - Contoh hasil tiap fungsi yang diuji
// - Ringkasan jumlah test yang tersedia
// - `cargo test -p lesson_intermediate_14_testing` melaporkan semua test lulus

/// Menjumlahkan dua bilangan bulat.
///
/// Contoh: `add(2, 3)` menghasilkan `5`. Diverifikasi oleh `tests::add_menjumlahkan`.
fn add(a: i32, b: i32) -> i32 {
    a + b
}

/// Membagi `a` dengan `b`, mengembalikan `Err` bila pembagi nol.
///
/// Contoh: `divide(10, 2)` menghasilkan `Ok(5)`. Diverifikasi oleh
/// `tests::divide_oleh_nol_menghasilkan_error`.
fn divide(a: i32, b: i32) -> Result<i32, String> {
    if b == 0 {
        Err(String::from("pembagi tidak boleh nol"))
    } else {
        Ok(a / b)
    }
}

/// Memeriksa apakah `nilai` bilangan genap.
fn is_even(nilai: i64) -> bool {
    nilai % 2 == 0
}

/// Menghitung rata-rata; `None` bila slice kosong.
fn average(values: &[f64]) -> Option<f64> {
    if values.is_empty() {
        None
    } else {
        Some(values.iter().sum::<f64>() / values.len() as f64)
    }
}

/// Mengubah teks menjadi slug: huruf kecil dan spasi menjadi tanda hubung.
fn slugify(text: &str) -> String {
    let mut slug = String::new();
    for karakter in text.chars() {
        if karakter.is_alphanumeric() {
            slug.push(karakter.to_ascii_lowercase());
        } else if !slug.ends_with('-') && !slug.is_empty() {
            slug.push('-');
        }
    }
    slug.trim_end_matches('-').to_string()
}

/// Fungsi ini sengaja panik bila menerima nilai negatif, untuk demo `should_panic`.
fn wajib_positif(nilai: i32) -> i32 {
    assert!(nilai > 0, "nilai harus positif");
    nilai
}

fn main() {
    println!("=== Fungsi yang diuji ===");
    println!("  add(2, 3)              = {}", add(2, 3));
    println!("  divide(10, 2)          = {:?}", divide(10, 2));
    println!("  divide(1, 0)           = {:?}", divide(1, 0));
    println!("  is_even(42)            = {}", is_even(42));
    println!("  average(&[2.0, 4.0])   = {:?}", average(&[2.0, 4.0]));
    println!("  slugify(\"Belajar Rust\") = {}", slugify("Belajar Rust"));
    println!("  wajib_positif(7)       = {}", wajib_positif(7));

    println!("=== Ringkasan ===");
    println!("  7 unit test siap dijalankan dengan:");
    println!("  cargo test -p lesson_intermediate_14_testing");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_menjumlahkan() {
        assert_eq!(add(2, 3), 5);
        assert_eq!(add(-1, 1), 0);
    }

    #[test]
    fn divide_menghasilkan_hasil_benar() {
        assert_eq!(divide(10, 2), Ok(5));
        assert_eq!(divide(-9, 3), Ok(-3));
    }

    #[test]
    fn divide_oleh_nol_menghasilkan_error() {
        let hasil = divide(1, 0);
        assert!(hasil.is_err());
        assert_eq!(hasil.unwrap_err(), "pembagi tidak boleh nol");
    }

    #[test]
    fn is_even_memeriksa_paritas() {
        assert!(is_even(0));
        assert!(is_even(42));
        assert!(!is_even(7));
    }

    #[test]
    fn average_menangani_slice() {
        assert_eq!(average(&[]), None);
        let rata = average(&[2.0, 4.0]).unwrap();
        assert!((rata - 3.0).abs() < f64::EPSILON);
    }

    #[test]
    fn slugify_merapikan_teks() {
        assert_eq!(slugify("Belajar Rust"), "belajar-rust");
        assert_eq!(slugify("  Hello, World!  "), "hello-world");
        assert_eq!(slugify(""), "");
    }

    #[test]
    #[should_panic(expected = "nilai harus positif")]
    fn wajib_positif_panik_untuk_negatif() {
        wajib_positif(-1);
    }
}
