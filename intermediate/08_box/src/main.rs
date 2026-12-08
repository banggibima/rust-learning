// Lesson box: Box<T>, Tipe Rekursif, dan Trait Object Box<dyn Trait>
//
// Apa yang dipelajari:
// - `Box<T>` untuk menaruh nilai di heap dan memindahkan kepemilikannya
// - Tipe rekursif: linked list sederhana berbasis `Box`
// - `Box<dyn Trait>` sebagai trait object dengan dynamic dispatch
// - Kapan `Box` dibutuhkan: ukuran tidak diketahui atau kepemilikan tunggal
//
// Output yang diharapkan:
// - Nilai di dalam Box yang bisa di-deref dan diubah
// - Isi linked list beserta jumlah elemen dan total nilainya
// - Suara dari kumpulan hewan dan robot lewat trait object

#[derive(Debug)]
enum List {
    Cons(i32, Box<List>),
    Nil,
}

impl List {
    fn push(self, value: i32) -> Self {
        List::Cons(value, Box::new(self))
    }

    fn len(&self) -> usize {
        match self {
            List::Cons(_, next) => 1 + next.len(),
            List::Nil => 0,
        }
    }

    fn sum(&self) -> i32 {
        match self {
            List::Cons(value, next) => value + next.sum(),
            List::Nil => 0,
        }
    }

    fn show(&self) {
        let mut current = self;
        let mut items = Vec::new();
        while let List::Cons(value, next) = current {
            items.push(value.to_string());
            current = next;
        }
        println!("  [{}]", items.join(" -> "));
    }
}

trait Speaker {
    fn name(&self) -> &str;
    fn speak(&self) -> String;
}

struct Dog;
struct Cat;
struct Robot {
    id: u32,
}

impl Speaker for Dog {
    fn name(&self) -> &str {
        "anjing"
    }

    fn speak(&self) -> String {
        String::from("guk guk")
    }
}

impl Speaker for Cat {
    fn name(&self) -> &str {
        "kucing"
    }

    fn speak(&self) -> String {
        String::from("meong")
    }
}

impl Speaker for Robot {
    fn name(&self) -> &str {
        "robot"
    }

    fn speak(&self) -> String {
        format!("bip bip dari unit {}", self.id)
    }
}

fn main() {
    println!("=== Box dasar ===");
    let mut boxed = Box::new(41);
    *boxed += 1;
    println!("  nilai: {boxed}, deref eksplisit: {}", *boxed);
    println!(
        "  ukuran Box<i32>: {} byte",
        std::mem::size_of::<Box<i32>>()
    );

    println!("=== Linked list rekursif ===");
    let list = List::Nil.push(10).push(20).push(30);
    list.show();
    println!("  panjang: {}", list.len());
    println!("  jumlah nilai: {}", list.sum());

    println!("=== Box<dyn Trait> ===");
    let speakers: Vec<Box<dyn Speaker>> =
        vec![Box::new(Dog), Box::new(Cat), Box::new(Robot { id: 7 })];
    for speaker in &speakers {
        println!("  {} berbunyi: {}", speaker.name(), speaker.speak());
    }
    println!("  jumlah speaker: {}", speakers.len());
}
