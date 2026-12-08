// Lesson unsafe_rust: Unsafe Rust
//
// Apa yang dipelajari:
// - Raw pointer: dereference, baca, dan tulis
// - unsafe fn dan kontrak keamanan yang harus dipenuhi pemanggil
// - get_unchecked dan from_utf8_unchecked
// - Konsekuensi undefined behavior bila kontrak dilanggar
//
// Output yang diharapkan: pembacaan/penulisan aman lewat pointer, hasil
// slice tanpa bounds check, dan string dari byte valid, tanpa panic.

fn main() {
    println!("=== raw pointer: baca dan tulis ===");
    let mut value = 41i32;
    let pointer = &mut value as *mut i32;

    // Safety: pointer berasal dari &mut value yang masih hidup.
    unsafe {
        *pointer += 1;
        println!("  nilai via pointer: {}", *pointer);
    }
    println!("  nilai asli setelah ditulis: {value}");
    assert_eq!(value, 42);

    println!("=== raw pointer ke elemen array ===");
    let numbers = [10u8, 20, 30, 40];
    let base = numbers.as_ptr();
    // Safety: offset 2 masih berada di dalam array (len 4).
    let third = unsafe { *base.add(2) };
    println!("  elemen ke-2 (0-based): {third}");
    assert_eq!(third, 30);

    println!("=== unsafe fn + kontrak keamanan ===");
    // Pemanggil wajib menjamin pointer valid dan index dalam batas.
    unsafe fn read_at(pointer: *const u8, index: usize) -> u8 {
        // Safety: kontrak diteruskan dari pemanggil; blok unsafe eksplisit
        // membuat batas operasi berbahaya terlihat jelas.
        unsafe { *pointer.add(index) }
    }

    // Safety: numbers.as_ptr() valid untuk 0..4, index 1 valid.
    let second = unsafe { read_at(numbers.as_ptr(), 1) };
    println!("  read_at(1) = {second}");

    println!("=== get_unchecked ===");
    let values = vec![1, 2, 3, 4, 5];
    // Safety: index 3 < values.len().
    let unchecked = unsafe { *values.get_unchecked(3) };
    println!("  get_unchecked(3) = {unchecked}");
    println!("  versi aman get(3) = {:?}", values.get(3));
    // Jika index di luar batas, hasilnya undefined behavior, bukan panic.

    println!("=== from_utf8_unchecked ===");
    let bytes: &[u8] = b"Rust aman tanpa panic";
    // Safety: bytes dijamin UTF-8 valid karena berasal dari string literal.
    let text = unsafe { std::str::from_utf8_unchecked(bytes) };
    println!("  teks: {text}");
    println!(
        "  cek ulang dengan API aman: {}",
        std::str::from_utf8(bytes).is_ok()
    );

    println!("=== safety contract yang harus dijaga ===");
    println!("  1. Pointer tidak null dan tidak dangling.");
    println!("  2. Alignment sesuai tipe target.");
    println!("  3. Tidak ada aliasing &mut ganda.");
    println!("  4. Index berada dalam batas alokasi.");
    println!("  5. Byte untuk str benar-benar UTF-8.");
    println!("  Melanggar salah satunya = undefined behavior, bukan error biasa.");

    println!("=== unsafe block bukan izin bebas ===");
    println!("  Compiler tidak memeriksa isi unsafe block.");
    println!("  Tanggung jawab berpindah ke programmer dan review kode.");
    println!("=== selesai ===");
}
