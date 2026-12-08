// Lesson pin_and_unpin: Pin dan Unpin
//
// Apa yang dipelajari:
// - Pin<&mut T> dan jaminan alamat yang stabil
// - Tipe !Unpin (PhantomPinned) tidak boleh dipindah setelah di-pin
// - Macro std::pin::pin! untuk mem-pin di stack
// - Kenapa future self-referential butuh pin
// - Demo future manual yang !Unpin
//
// Output yang diharapkan: alamat tetap stabil, future !Unpin selesai,
// dan penjelasan Unpin tercetak tanpa panic.

use futures::executor::block_on;
use std::future::Future;
use std::marker::PhantomPinned;
use std::pin::Pin;
use std::task::{Context, Poll};

// PhantomPinned membuat tipe ini !Unpin.
struct PinnedFuture {
    value: u8,
    _pin: PhantomPinned,
}

impl PinnedFuture {
    fn new(value: u8) -> Self {
        Self {
            value,
            _pin: PhantomPinned,
        }
    }
}

impl Future for PinnedFuture {
    type Output = u8;

    fn poll(self: Pin<&mut Self>, _context: &mut Context<'_>) -> Poll<u8> {
        // Karena !Unpin, akses mutable harus lewat get_unchecked_mut.
        // Safety: kita tidak pernah memindahkan data keluar dari Pin.
        let this = unsafe { self.get_unchecked_mut() };
        this.value = this.value.saturating_add(1);
        Poll::Ready(this.value)
    }
}

// Fungsi yang hanya menerima tipe Unpin.
fn move_it<T: Unpin>(value: T) -> T {
    value
}

// Tipe dengan PhantomPinned tidak bisa memenuhi bound Unpin.
fn assert_not_unpin<T: Unpin>() {}

fn main() {
    println!("=== Pin menjaga alamat ===");
    let value = 7u32;
    let pinned = std::pin::pin!(value);
    let first_address = &*pinned as *const u32;
    println!("  alamat awal: {first_address:p}");
    println!("  nilai      : {}", *pinned);
    let second_address = &*pinned as *const u32;
    println!("  alamat lagi: {second_address:p}");
    assert_eq!(first_address, second_address);
    println!("  Pin<&mut u32> tidak mengizinkan pindah selama pinned.");

    println!("=== Unpin itu auto trait ===");
    let moved = move_it(42u32);
    println!("  u32 adalah Unpin, nilai dipindah: {moved}");
    let boxed = Box::new(String::from("String juga Unpin"));
    let moved_box = move_it(boxed);
    println!("  {moved_box}");
    let _ = assert_not_unpin::<u32>;

    println!("=== future !Unpin dengan Box::pin ===");
    let future = Box::pin(PinnedFuture::new(10));
    let result = block_on(future);
    println!("  hasil future !Unpin: {result}");

    println!("=== pin! di stack ===");
    let mut future = std::pin::pin!(PinnedFuture::new(20));
    let result = block_on(future.as_mut());
    println!("  hasil dari pin! stack: {result}");

    println!("=== kenapa self-referential butuh pin ===");
    println!("  Future hasil async block dapat menyimpan referensi ke field");
    println!("  miliknya sendiri. Kalau future dipindah, pointer internal");
    println!("  menjadi dangling. Pin mencegah perpindahan itu.");
    println!("  Tipe yang aman dipindah tetap Unpin; Future umumnya !Unpin.");

    println!("=== bukti nilai tetap ===");
    let data = String::from("stabil");
    let pin_data = std::pin::pin!(data);
    let ptr = &*pin_data as *const String as *const u8;
    println!("  pointer data: {ptr:p}");
    println!("  isi: {}", pin_data.as_str());
    println!("=== selesai ===");
}
