// Lesson ffi: Foreign Function Interface
//
// Apa yang dipelajari:
// - extern "C" untuk memanggil fungsi dari library C (libc)
// - ABI C dan tipe padanannya: c_int, c_char
// - CString / CStr dan keamanan string berakhiran NUL
// - Null safety dan validitas pointer pada batas FFI
//
// Output yang diharapkan: abs dan strlen dari libc mengembalikan nilai
// yang benar, tanpa panic dan tanpa menunggu input.

use std::ffi::{CStr, CString, c_char, c_int};

// ABI "C" berarti pemanggilan mengikuti konvensi platform (System V di
// macOS/Linux). Di macOS simbol libc berada di libSystem yang otomatis
// ditautkan; karena itu #[link(name = "c")] tidak diperlukan di sini.
unsafe extern "C" {
    fn abs(input: c_int) -> c_int;
    fn strlen(text: *const c_char) -> usize;
    fn toupper(character: c_int) -> c_int;
}

fn main() {
    println!("=== memanggil abs dari libc ===");
    // Safety: abs tidak memiliki prasyarat khusus selain tipe yang benar.
    let negative = unsafe { abs(-42) };
    let positive = unsafe { abs(7) };
    println!("  abs(-42) = {negative}");
    println!("  abs(7)   = {positive}");
    assert_eq!(negative, 42);

    println!("=== CString -> pointer C ===");
    let owned = CString::new("Rust FFI").expect("tidak boleh mengandung NUL");
    // as_ptr() memberi pointer ke buffer yang diakhiri byte 0.
    let pointer = owned.as_ptr();
    println!("  pointer valid selama CString hidup: {pointer:p}");

    println!("=== strlen lewat FFI ===");
    // Safety: pointer berasal dari CString yang masih hidup dan
    // diakhiri NUL, sehingga strlen berhenti di batas yang benar.
    let length = unsafe { strlen(pointer) };
    println!("  strlen = {length} byte");
    assert_eq!(length, "Rust FFI".len());

    println!("=== CStr -> &str ===");
    // Safety: pointer menunjuk string NUL-terminated yang valid.
    let borrowed = unsafe { CStr::from_ptr(pointer) };
    let text = borrowed.to_str().expect("dijamin UTF-8");
    println!("  isi CStr = {text:?}");
    println!("  panjang menurut Rust = {}", text.len());

    println!("=== toupper lewat FFI ===");
    let letters = [b'r', b'u', b's', b't'];
    let upper: String = letters
        .iter()
        // Safety: toupper hanya menerima nilai c_int, tidak ada pointer.
        .map(|&byte| unsafe { toupper(byte as c_int) } as u8 as char)
        .collect();
    println!("  hasil toupper = {upper}");

    println!("=== null safety ===");
    let null: *const c_char = std::ptr::null();
    println!("  pointer null = {null:p}");
    println!("  Jangan pernah mengirim null ke strlen; itu undefined behavior.");
    println!("  CString::new menolak string yang mengandung byte NUL internal.");
    println!("  CStr::from_ptr tidak menyalin data dan tidak memeriksa null.");

    println!("=== aturan di batas FFI ===");
    println!("  1. Tipe harus cocok dengan deklarasi C (c_int, c_char, dst).");
    println!("  2. Pointer harus valid, aligned, dan hidup selama panggilan.");
    println!("  3. String C wajib NUL-terminated; Rust String tidak.");
    println!("  4. Kepemilikan memori harus jelas: siapa yang free?");
    println!("  5. Panic tidak boleh menyeberang batas extern \"C\".");
    println!("=== selesai ===");
}
