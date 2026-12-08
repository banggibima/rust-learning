// Lesson futures: Future Manual
//
// Apa yang dipelajari:
// - Trait Future dan method poll
// - Poll::Pending vs Poll::Ready
// - Waker: memberi tahu executor agar mem-poll ulang
// - Menggabungkan dua future secara manual
// - Membuat block_on sederhana dengan std
//
// Output yang diharapkan: hitung mundur, dua future yang digabung, dan
// future yang Pending satu kali, semuanya selesai tanpa panic.

use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context, Poll, Wake, Waker};

// Waker no-op: cukup untuk executor busy-loop yang langsung poll ulang.
struct NoopWaker;

impl Wake for NoopWaker {
    fn wake(self: Arc<Self>) {}
}

fn noop_waker() -> Waker {
    Waker::from(Arc::new(NoopWaker))
}

// block_on minimal: poll sampai Ready. Karena semua future di sini
// dijamin membuat progress, busy loop tidak akan berputar selamanya.
fn block_on<F: Future>(future: F) -> F::Output {
    let waker = noop_waker();
    let mut context = Context::from_waker(&waker);
    let mut future = Box::pin(future);

    loop {
        match future.as_mut().poll(&mut context) {
            Poll::Ready(value) => return value,
            Poll::Pending => std::thread::yield_now(),
        }
    }
}

// Future manual: setiap poll mengurangi counter.
struct Countdown {
    remaining: u8,
}

impl Future for Countdown {
    type Output = &'static str;

    fn poll(mut self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<Self::Output> {
        if self.remaining == 0 {
            return Poll::Ready("liftoff");
        }

        self.remaining -= 1;
        println!("  hitung mundur: {}", self.remaining);

        // Beri tahu executor bahwa future ini siap dipoll lagi.
        context.waker().wake_by_ref();
        Poll::Pending
    }
}

// Menggabungkan dua future. Keduanya harus Unpin agar bisa di-proyeksikan
// dengan aman lewat get_mut.
struct Join2<A: Future + Unpin, B: Future + Unpin>
where
    A::Output: Unpin,
    B::Output: Unpin,
{
    a: A,
    b: B,
    result_a: Option<A::Output>,
    result_b: Option<B::Output>,
}

impl<A: Future + Unpin, B: Future + Unpin> Join2<A, B>
where
    A::Output: Unpin,
    B::Output: Unpin,
{
    fn new(a: A, b: B) -> Self {
        Self {
            a,
            b,
            result_a: None,
            result_b: None,
        }
    }
}

impl<A: Future + Unpin, B: Future + Unpin> Future for Join2<A, B>
where
    A::Output: Unpin,
    B::Output: Unpin,
{
    type Output = (A::Output, B::Output);

    fn poll(self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<Self::Output> {
        let this = self.get_mut();

        if this.result_a.is_none() {
            if let Poll::Ready(value) = Pin::new(&mut this.a).poll(context) {
                this.result_a = Some(value);
            }
        }

        if this.result_b.is_none() {
            if let Poll::Ready(value) = Pin::new(&mut this.b).poll(context) {
                this.result_b = Some(value);
            }
        }

        match (this.result_a.take(), this.result_b.take()) {
            (Some(a), Some(b)) => Poll::Ready((a, b)),
            (a, b) => {
                this.result_a = a;
                this.result_b = b;
                Poll::Pending
            }
        }
    }
}

fn main() {
    println!("=== Future manual: Countdown ===");
    let result = block_on(Countdown { remaining: 3 });
    println!("  hasil: {result}");

    println!("=== gabung dua future ===");
    let joined = block_on(Join2::new(
        Countdown { remaining: 1 },
        Countdown { remaining: 3 },
    ));
    println!("  hasil gabungan: {joined:?}");

    println!("=== penjelasan ===");
    println!("  Future hanyalah trait dengan poll().");
    println!("  Pending berarti 'belum siap, poll lagi nanti'.");
    println!("  Waker adalah kanal pemberitahuan dari future ke executor.");
    println!("  Di executor nyata, thread bisa parkir alih-alih busy loop.");
    println!("=== selesai ===");
}
