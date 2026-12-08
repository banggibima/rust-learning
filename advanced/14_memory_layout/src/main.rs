// Lesson memory_layout: Memory Layout
//
// Apa yang dipelajari:
// - size_of dan align_of untuk tipe umum
// - repr(C) vs repr(Rust): urutan field dan padding
// - Field reordering oleh compiler pada repr(Rust)
// - MaybeUninit untuk memori yang belum diinisialisasi
//
// Output yang diharapkan: ukuran, alignment, dan offset field tercetak;
// program tidak membaca memori yang belum diinisialisasi.

use std::mem::{MaybeUninit, align_of, offset_of, size_of};

// repr(C): urutan field dipertahankan seperti ditulis.
#[repr(C)]
struct CApi {
    tag: u8,
    code: u32,
    flags: u8,
}

// repr(Rust): compiler bebas menyusun ulang field untuk menghemat padding.
struct RustLayout {
    tag: u8,
    code: u32,
    flags: u8,
}

// Struct dengan padding eksplisit untuk perbandingan.
#[repr(C)]
struct Pair {
    first: u8,
    second: u64,
}

fn show_layout<T>(name: &str) {
    println!(
        "  {:<22} size = {:>2}, align = {:>2}",
        name,
        size_of::<T>(),
        align_of::<T>()
    );
}

fn main() {
    println!("=== ukuran tipe primitif ===");
    show_layout::<u8>("u8");
    show_layout::<u16>("u16");
    show_layout::<u32>("u32");
    show_layout::<u64>("u64");
    show_layout::<usize>("usize");
    show_layout::<char>("char");
    show_layout::<bool>("bool");
    show_layout::<(u8, u8)>("(u8, u8)");
    show_layout::<Option<u8>>("Option<u8>");
    show_layout::<Option<&u8>>("Option<&u8>");
    show_layout::<String>("String");
    show_layout::<Vec<u8>>("Vec<u8>");
    show_layout::<&[u8]>("&[u8]");
    show_layout::<Box<u8>>("Box<u8>");

    println!("=== repr(C): urutan tetap + padding ===");
    show_layout::<CApi>("CApi (repr C)");
    println!("  offset tag   = {}", offset_of!(CApi, tag));
    println!(
        "  offset code  = {} (butuh align 4)",
        offset_of!(CApi, code)
    );
    println!("  offset flags = {}", offset_of!(CApi, flags));
    println!("  total 12 byte: 1 + 3 padding + 4 + 1 + 3 padding.");

    println!("=== repr(Rust): field boleh disusun ulang ===");
    show_layout::<RustLayout>("RustLayout");
    println!(
        "  offset code = {}, tag = {}, flags = {}",
        offset_of!(RustLayout, code),
        offset_of!(RustLayout, tag),
        offset_of!(RustLayout, flags)
    );
    println!("  Ukuran menyusut menjadi 8 byte karena compiler mengurutkan field.");

    println!("=== padding pada struct repr(C) ===");
    show_layout::<Pair>("Pair (repr C)");
    println!(
        "  offset first = {}, second = {}",
        offset_of!(Pair, first),
        offset_of!(Pair, second)
    );
    println!("  7 byte padding muncul agar second selaras 8 byte.");

    println!("=== array dan tuple ===");
    println!("  [u8; 4]  size = {}", size_of::<[u8; 4]>());
    println!("  [u32; 4] size = {}", size_of::<[u32; 4]>());
    println!("  (u8, u32) size = {}", size_of::<(u8, u32)>());

    println!("=== MaybeUninit singkat ===");
    let mut slot: MaybeUninit<u64> = MaybeUninit::uninit();
    slot.write(0xDEAD_BEEF);
    // Safety: slot baru saja ditulis, sehingga inisialisasinya valid.
    let value = unsafe { slot.assume_init() };
    println!("  nilai = {value:#X}");
    println!("  MaybeUninit menghindari inisialisasi awal yang tidak perlu.");
    println!("  Membaca assume_init tanpa write sebelumnya adalah UB.");

    println!("=== kesimpulan ===");
    println!("  repr(C) untuk FFI/layout yang dijamin.");
    println!("  repr(Rust) untuk optimisasi ukuran oleh compiler.");
    println!("=== selesai ===");
}
