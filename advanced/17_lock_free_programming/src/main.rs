// Lesson lock_free_programming: Lock-Free Programming
//
// Apa yang dipelajari:
// - AtomicUsize, AtomicBool, dan AtomicPtr
// - Memory ordering: Relaxed, Acquire, Release, SeqCst
// - Compare-and-swap (CAS) loop
// - Spinlock sederhana dengan UnsafeCell + AtomicBool
//
// Output yang diharapkan: counter atomik mencapai nilai akhir yang benar,
// CAS max berhasil, pointer atomik terbaca, dan spinlock aman dipakai
// dua thread, tanpa deadlock.

use std::cell::UnsafeCell;
use std::ops::{Deref, DerefMut};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicPtr, AtomicUsize, Ordering};
use std::thread;

// Spinlock minimal. UnsafeCell memberi izin mutasi di balik &self.
struct SpinLock<T> {
    locked: AtomicBool,
    data: UnsafeCell<T>,
}

// Safety: akses ke data hanya terjadi saat lock dipegang, dan hanya
// satu thread yang bisa memegang lock pada satu waktu.
unsafe impl<T: Send> Sync for SpinLock<T> {}

impl<T> SpinLock<T> {
    fn new(data: T) -> Self {
        Self {
            locked: AtomicBool::new(false),
            data: UnsafeCell::new(data),
        }
    }

    fn lock(&self) -> SpinGuard<'_, T> {
        // Acquire: operasi setelah lock tidak boleh bergeser ke atas.
        while self
            .locked
            .compare_exchange_weak(false, true, Ordering::Acquire, Ordering::Relaxed)
            .is_err()
        {
            std::hint::spin_loop();
        }
        SpinGuard { lock: self }
    }
}

struct SpinGuard<'a, T> {
    lock: &'a SpinLock<T>,
}

impl<T> Deref for SpinGuard<'_, T> {
    type Target = T;

    fn deref(&self) -> &T {
        // Safety: guard memegang lock, sehingga tidak ada &mut lain.
        unsafe { &*self.lock.data.get() }
    }
}

impl<T> DerefMut for SpinGuard<'_, T> {
    fn deref_mut(&mut self) -> &mut T {
        // Safety: guard memegang lock secara eksklusif.
        unsafe { &mut *self.lock.data.get() }
    }
}

impl<T> Drop for SpinGuard<'_, T> {
    fn drop(&mut self) {
        // Release: tulisan di dalam lock terlihat sebelum lock dilepas.
        self.lock.locked.store(false, Ordering::Release);
    }
}

// CAS loop: naikkan nilai hanya jika masih sama dengan yang dibaca.
fn atomic_max(cell: &AtomicUsize, candidate: usize) {
    let mut current = cell.load(Ordering::Relaxed);
    while candidate > current {
        match cell.compare_exchange_weak(current, candidate, Ordering::SeqCst, Ordering::Relaxed) {
            Ok(_) => break,
            Err(observed) => current = observed,
        }
    }
}

fn main() {
    println!("=== AtomicUsize fetch_add ===");
    let counter = Arc::new(AtomicUsize::new(0));
    let mut handles = Vec::new();
    for _ in 0..2 {
        let counter = Arc::clone(&counter);
        handles.push(thread::spawn(move || {
            for _ in 0..1_000 {
                counter.fetch_add(1, Ordering::Relaxed);
            }
        }));
    }
    for handle in handles {
        handle.join().expect("thread counter panic");
    }
    println!("  counter akhir = {}", counter.load(Ordering::SeqCst));
    assert_eq!(counter.load(Ordering::SeqCst), 2_000);

    println!("=== AtomicBool swap ===");
    let ready = AtomicBool::new(false);
    let previous = ready.swap(true, Ordering::AcqRel);
    println!("  nilai sebelum swap = {previous}");
    println!("  nilai sekarang     = {}", ready.load(Ordering::Acquire));

    println!("=== AtomicPtr ===");
    let mut value = 0xCAFEu64;
    let pointer = AtomicPtr::new(&mut value as *mut u64);
    // Safety: pointer menunjuk value yang masih hidup.
    let observed = unsafe { *pointer.load(Ordering::Acquire) };
    println!("  nilai via AtomicPtr = {observed:#X}");
    let old = pointer.swap(std::ptr::null_mut(), Ordering::AcqRel);
    println!("  pointer lama tidak null: {}", !old.is_null());
    println!(
        "  pointer sekarang null: {}",
        pointer.load(Ordering::Acquire).is_null()
    );

    println!("=== CAS loop atomic_max ===");
    let maximum = AtomicUsize::new(10);
    for candidate in [5, 30, 20, 42, 7] {
        atomic_max(&maximum, candidate);
    }
    println!("  nilai maksimum = {}", maximum.load(Ordering::SeqCst));
    assert_eq!(maximum.load(Ordering::SeqCst), 42);

    println!("=== spinlock dengan dua thread ===");
    let shared = Arc::new(SpinLock::new(0u64));
    let mut handles = Vec::new();
    for _ in 0..2 {
        let shared = Arc::clone(&shared);
        handles.push(thread::spawn(move || {
            for _ in 0..5_000 {
                let mut guard = shared.lock();
                *guard += 1;
            }
        }));
    }
    for handle in handles {
        handle.join().expect("thread spinlock panic");
    }
    println!("  total = {}", *shared.lock());
    assert_eq!(*shared.lock(), 10_000);

    println!("=== ordering ===");
    println!("  Relaxed : atomik saja, tanpa sinkronisasi urutan.");
    println!("  Acquire : baca; operasi setelahnya tidak naik ke atas.");
    println!("  Release : tulis; operasi sebelumnya tidak turun ke bawah.");
    println!("  SeqCst  : total order global, paling mudah dipahami.");
    println!("=== selesai ===");
}
