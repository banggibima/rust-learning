// Lesson functions: Fungsi
//
// Apa yang dipelajari:
// - Fungsi dengan parameter dan nilai return
// - Statement vs expression (blok menghasilkan nilai)
// - Multiple return melalui tuple
// - Nested function dan perbedaannya dengan closure
//
// Output yang diharapkan:
// luas(4, 5) = 20
// x = 7, y = 15
// min = 3, maks = 12, rata = 7.00
// kuadrat(9) = 81
// cek_umur(15) = belum boleh

fn main() {
    println!("=== Parameter dan Return ===");

    println!("luas(4, 5) = {}", luas(4, 5));
    println!("sapaan(\"Bima\") = {}", sapaan("Bima"));

    println!("=== Statement vs Expression ===");

    // Statement tidak menghasilkan nilai; expression menghasilkan nilai.
    let x = 7; // statement
    let y = {
        let z = x * 2; // statement di dalam blok
        z + 1 // expression terakhir = nilai blok
    };
    println!("x = {x}, y = {y}");

    println!("=== Multiple Return via Tuple ===");

    let (min, maks, rata) = statistik(&[8, 3, 12, 5]);
    println!("min = {min}, maks = {maks}, rata = {rata:.2}");

    println!("=== Nested Function ===");

    fn kuadrat(n: i32) -> i32 {
        n * n
    }
    println!("kuadrat(9) = {}", kuadrat(9));

    // Nested fn tidak menangkap variabel luar; untuk itu pakai closure.
    let faktor = 3;
    let kali = |n: i32| n * faktor;
    println!("closure kali(5) = {}", kali(5));

    println!("=== Early Return ===");

    println!("cek_umur(15) = {}", cek_umur(15));
    println!("cek_umur(20) = {}", cek_umur(20));

    println!("=== Selesai ===");
}

fn luas(panjang: i32, lebar: i32) -> i32 {
    // Baris terakhir tanpa `;` adalah nilai return.
    panjang * lebar
}

fn sapaan(nama: &str) -> String {
    // `return` eksplisit juga valid, biasanya untuk early return.
    format!("Halo, {nama}!")
}

fn statistik(data: &[i32]) -> (i32, i32, f64) {
    let mut min = data[0];
    let mut maks = data[0];
    let mut total = 0;
    for &n in data {
        if n < min {
            min = n;
        }
        if n > maks {
            maks = n;
        }
        total += n;
    }
    let rata = total as f64 / data.len() as f64;
    (min, maks, rata)
}

fn cek_umur(umur: u32) -> &'static str {
    if umur < 17 {
        return "belum boleh"; // early return
    }
    "boleh"
}
