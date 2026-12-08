// Lesson operators: Operator
//
// Apa yang dipelajari:
// - Operator aritmatika dan integer division
// - Operator perbandingan dan logika (short-circuit)
// - Operator bitwise
// - Operator assignment gabungan (+=, &=, <<=, dan lainnya)
//
// Output yang diharapkan:
// 17 + 5 = 22
// 17 / 5 = 3 (integer division)
// tiket AND vaksin = false
// 1100 & 1010 = 1000
// total setelah %= 7 = 6

fn main() {
    println!("=== Aritmatika ===");

    let a = 17;
    let b = 5;
    println!("{a} + {b} = {}", a + b);
    println!("{a} - {b} = {}", a - b);
    println!("{a} * {b} = {}", a * b);
    println!("{a} / {b} = {} (integer division)", a / b);
    println!("{a} % {b} = {}", a % b);
    println!("float: {a}.0 / {b}.0 = {:.2}", a as f64 / b as f64);

    println!("=== Perbandingan ===");

    println!("{a} == {b} -> {}", a == b);
    println!("{a} != {b} -> {}", a != b);
    println!("{a} > {b} -> {}", a > b);
    println!("{a} <= {b} -> {}", a <= b);

    println!("=== Logika ===");

    let punya_tiket = true;
    let sudah_vaksin = false;
    println!("tiket AND vaksin = {}", punya_tiket && sudah_vaksin);
    println!("tiket OR vaksin = {}", punya_tiket || sudah_vaksin);
    println!("NOT tiket = {}", !punya_tiket);
    // `&&` dan `||` short-circuit: sisi kanan tidak dievaluasi bila tidak perlu.

    println!("=== Bitwise ===");

    let m = 0b1100; // 12
    let n = 0b1010; // 10
    println!("{m:04b} & {n:04b} = {:04b}", m & n);
    println!("{m:04b} | {n:04b} = {:04b}", m | n);
    println!("{m:04b} ^ {n:04b} = {:04b}", m ^ n);
    println!("!{m:04b} (i32) = {}", !m);
    println!("{m} << 1 = {}", m << 1);
    println!("{m} >> 2 = {}", m >> 2);

    println!("=== Assignment ===");

    let mut total = 100;
    total += 20;
    println!("total += 20 -> {total}");
    total -= 5;
    println!("total -= 5  -> {total}");
    total *= 2;
    println!("total *= 2  -> {total}");
    total /= 3;
    println!("total /= 3  -> {total}");
    total %= 7;
    println!("total setelah %= 7 = {total}");

    let mut bit = 0b1010;
    bit &= 0b1100;
    println!("bit &= 1100 -> {bit:04b}");
    bit |= 0b0001;
    println!("bit |= 0001 -> {bit:04b}");
    bit <<= 1;
    println!("bit <<= 1   -> {bit:04b}");

    println!("=== Selesai ===");
}
