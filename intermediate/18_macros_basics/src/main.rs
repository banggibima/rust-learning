// Lesson macros_basics: macro_rules!, Beberapa Pola, Repetisi, dan Hygiene
//
// Apa yang dipelajari:
// - Mendefinisikan `macro_rules!` dengan satu dan beberapa pola
// - Repetisi `$( ... ),*` untuk menerima jumlah argumen bebas
// - Hygiene: variabel lokal di dalam macro tidak bentrok dengan pemanggil
// - Memilih macro atau fungsi biasa sesuai kebutuhan
//
// Output yang diharapkan:
// - Sapaan dan nilai maksimum dari macro sederhana
// - Vec dan baris cetak yang dibangun lewat repetisi
// - Getter yang dihasilkan macro untuk struct
// - Bukti hygiene dan perbedaan macro dengan fungsi biasa

macro_rules! sapa {
    () => {
        println!("  halo dari macro_rules!")
    };
}

macro_rules! max_of {
    ($a:expr, $b:expr) => {{
        let kiri = $a;
        let kanan = $b;
        if kiri > kanan { kiri } else { kanan }
    }};
}

macro_rules! daftar {
    ($($nilai:expr),+ $(,)?) => {
        vec![$($nilai),+]
    };
}

macro_rules! cetak_label {
    ($label:expr => $($nilai:expr),+ $(,)?) => {{
        let isi: Vec<String> = vec![$($nilai.to_string()),+];
        println!("  {}: {}", $label, isi.join(", "));
    }};
}

/// Macro yang menerima daftar ekspresi dan menjumlahkannya secara rekursif.
macro_rules! jumlahkan {
    () => {
        0
    };
    ($kepala:expr $(, $ekor:expr)*) => {
        $kepala + jumlahkan!($($ekor),*)
    };
}

/// Macro pembuat method getter: nama method, tipe target, dan nama field.
macro_rules! buat_getter {
    ($nama:ident, $tipe:ty, $field:ident) => {
        fn $nama(&self) -> &$tipe {
            &self.$field
        }
    };
}

struct Mahasiswa {
    nama: String,
    umur: u32,
}

impl Mahasiswa {
    fn new(nama: &str, umur: u32) -> Self {
        Self {
            nama: String::from(nama),
            umur,
        }
    }

    buat_getter!(nama, str, nama);
    buat_getter!(umur, u32, umur);
}

/// Fungsi biasa untuk perbandingan dengan macro.
fn kuadrat(nilai: i32) -> i32 {
    nilai * nilai
}

/// Macro yang menjaga ekspresi tetap utuh dengan tanda kurung.
macro_rules! kuadrat_macro {
    ($x:expr) => {
        ($x) * ($x)
    };
}

/// Hygiene: `nilai` di dalam macro tidak sama dengan `nilai` milik pemanggil.
macro_rules! hitung_lokal {
    () => {{
        let nilai = 100;
        nilai
    }};
}

fn main() {
    println!("=== Pola dasar dan beberapa pola ===");
    sapa!();
    println!("  max_of(3, 9) = {}", max_of!(3, 9));

    println!("=== Repetisi ===");
    let angka = daftar![1, 2, 3, 4, 5];
    println!("  daftar: {angka:?}");
    cetak_label!("buah" => "apel", "jeruk", "mangga");
    cetak_label!("skor" => 90, 85, 77);
    println!("  jumlahkan!(1, 2, 3, 4) = {}", jumlahkan!(1, 2, 3, 4));

    println!("=== Macro menghasilkan method ===");
    let siswa = Mahasiswa::new("Rina", 21);
    println!("  nama: {}", siswa.nama());
    println!("  umur: {}", siswa.umur());

    println!("=== Hygiene ===");
    let nilai = 1;
    let hasil_macro = hitung_lokal!();
    println!("  nilai pemanggil: {nilai}");
    println!("  nilai dari macro: {hasil_macro}");
    println!("  keduanya terpisah karena hygiene");

    println!("=== Macro vs fungsi ===");
    println!("  kuadrat(1 + 2)          = {}", kuadrat(1 + 2));
    println!("  kuadrat_macro!(1 + 2)   = {}", kuadrat_macro!(1 + 2));
    println!("  tanpa tanda kurung, 1 + 2 * 1 + 2 akan menjadi 5");

    println!("=== Kapan memakai apa ===");
    println!("  fungsi: tipe jelas, bisa di-debug, lebih mudah dibaca");
    println!("  macro : argumen variadic, membuat kode, atau butuh pola sintaks");
}
