// Lesson advanced_macros: Macro Lanjutan
//
// Apa yang dipelajari:
// - Repetisi bersarang pada macro_rules!
// - TT muncher: rekursi memakan token satu per satu
// - Macro rekursif untuk membangun aksi berulang
// - Scope dan hygiene pada macro_rules!
//
// Output yang diharapkan: matriks, jumlah, hitungan identifier, dan hasil
// hygiene tercetak sesuai ekspektasi tanpa panic.

// Repetisi bersarang: pola luar memisahkan baris, pola dalam kolom.
macro_rules! matrix {
    ( $( [ $( $value:expr ),* $(,)? ] ),* $(,)? ) => {{
        let mut rows: Vec<Vec<i32>> = Vec::new();
        $(
            rows.push(vec![ $( $value ),* ]);
        )*
        rows
    }};
}

// TT muncher: setiap langkah memakan satu identifier sampai habis.
macro_rules! count_idents {
    ($($name:ident),* $(,)?) => {
        count_idents!(@step 0usize; $($name),*)
    };
    (@step $count:expr; ) => {
        $count
    };
    (@step $count:expr; $head:ident $(, $tail:ident)*) => {
        count_idents!(@step $count + 1usize; $($tail),*)
    };
}

// Macro rekursif: mendorong semua nilai ke Vec satu per satu.
macro_rules! push_all {
    ($vector:expr) => {};
    ($vector:expr, $head:expr $(, $tail:expr)*) => {{
        $vector.push($head);
        push_all!($vector $(, $tail)*);
    }};
}

// Repetisi untuk membuat fungsi aritmetika sederhana.
macro_rules! make_ops {
    ( $( $name:ident : $operator:tt ),* $(,)? ) => {
        $(
            fn $name(a: i64, b: i64) -> i64 {
                a $operator b
            }
        )*
    };
}

// Hygiene: variabel `temp` di dalam macro tidak bertabrakan dengan
// variabel `temp` di pemanggil.
macro_rules! with_temp {
    ($value:expr) => {{
        let temp = $value * 10;
        temp + 1
    }};
}

// Macro yang mencetak ekspresi beserta nilainya.
macro_rules! show {
    ($label:expr, $value:expr) => {
        println!("  {} = {}", $label, $value)
    };
}

fn main() {
    println!("=== repetisi bersarang (matrix) ===");
    let grid = matrix!([1, 2, 3], [4, 5, 6], [7, 8, 9]);
    for row in &grid {
        println!("  {row:?}");
    }
    let sum: i32 = grid.iter().flatten().sum();
    show!("jumlah matriks", sum);

    println!("=== TT muncher (count_idents) ===");
    let amount = count_idents!(alpha, beta, gamma, delta);
    show!("jumlah identifier", amount);

    println!("=== macro rekursif (push_all) ===");
    let mut collected = Vec::new();
    push_all!(collected, 3, 6, 9, 12);
    show!("isi Vec", format!("{collected:?}"));

    println!("=== repetisi dengan operator ===");
    make_ops!(tambah: +, kurang: -, kali: *, bagi: /);
    show!("tambah(7, 5)", tambah(7, 5));
    show!("kurang(7, 5)", kurang(7, 5));
    show!("kali(7, 5)", kali(7, 5));
    show!("bagi(20, 4)", bagi(20, 4));

    println!("=== hygiene ===");
    let temp = 100;
    let result = with_temp!(5);
    show!("hasil macro", result);
    show!("temp pemanggil", temp);
    println!("  `temp` di dalam macro tidak menimpa `temp` pemanggil.");

    println!("=== catatan ===");
    println!("  macro_rules! bekerja pada token, bukan tipe.");
    println!("  Rekursi harus punya kasus dasar agar berhenti.");
    println!("  Urutan aturan penting: kasus khusus diletakkan lebih dulu.");
    println!("=== selesai ===");
}
