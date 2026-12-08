// Lesson control_flow: Control Flow
//
// Apa yang dipelajari:
// - if, else if, dan else
// - if sebagai ekspresi yang menghasilkan nilai
// - loop dengan label, break, dan continue
// - while dan for range
//
// Output yang diharapkan:
// Grade B
// 7 adalah ganjil
// loop berhenti di baris 2
// kuadrat pertama > 50 = 64
// 1 2 3 4 5

fn main() {
    println!("=== if / else if / else ===");

    let nilai = 82;
    if nilai >= 90 {
        println!("Grade A");
    } else if nilai >= 80 {
        println!("Grade B");
    } else if nilai >= 70 {
        println!("Grade C");
    } else {
        println!("Grade D");
    }

    println!("=== if sebagai ekspresi ===");

    let angka = 7;
    let jenis = if angka % 2 == 0 { "genap" } else { "ganjil" };
    println!("{angka} adalah {jenis}");

    let status = if nilai >= 75 { "lulus" } else { "remedi" };
    println!("status = {status}");

    println!("=== loop dengan label ===");

    let mut baris = 0;
    'luar: loop {
        baris += 1;
        let mut kolom = 0;
        loop {
            kolom += 1;
            if kolom > 3 {
                continue 'luar; // lanjut ke iterasi label 'luar
            }
            if baris == 2 && kolom == 2 {
                break 'luar; // keluar dari loop luar
            }
            print!("({baris},{kolom}) ");
        }
    }
    println!();
    println!("loop berhenti di baris {baris}");

    println!("=== loop menghasilkan nilai ===");

    let mut counter = 0;
    let hasil = loop {
        counter += 1;
        if counter * counter > 50 {
            break counter * counter;
        }
    };
    println!("kuadrat pertama > 50 = {hasil}");

    println!("=== while ===");

    let mut sisa = 5;
    while sisa > 0 {
        print!("{sisa} ");
        sisa -= 1;
    }
    println!("-> liftoff!");

    println!("=== for range ===");

    for i in 1..=5 {
        print!("{i} ");
    }
    println!();

    for (indeks, huruf) in ["a", "b", "c"].iter().enumerate() {
        println!("indeks {indeks} = {huruf}");
    }

    // for dengan step manual memakai .step_by
    for i in (0..10).step_by(3) {
        print!("{i} ");
    }
    println!();

    println!("=== Selesai ===");
}
