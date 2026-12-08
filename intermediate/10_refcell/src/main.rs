// Lesson refcell: RefCell, Aturan Pinjam Runtime, dan Rc<RefCell<T>>
//
// Apa yang dipelajari:
// - `RefCell<T>` memindahkan pengecekan borrow dari compile time ke runtime
// - `borrow()` dan `borrow_mut()` beserta guard yang harus dijatuhkan
// - Pelanggaran aturan pinjam menghasilkan `Err`, bukan panic bila memakai `try_*`
// - Pola `Rc<RefCell<T>>` untuk pohon/graf dengan banyak pemilik
//
// Output yang diharapkan:
// - Dua pinjaman immutable bersamaan dan satu pinjaman mutable
// - Percobaan pinjaman ganda yang ditolak saat runtime
// - Mutasi nilai di balik reference immutable
// - Pohon yang bisa diubah lewat pemilik `Rc<RefCell<...>>`

use std::cell::RefCell;
use std::rc::Rc;

/// Fungsi ini hanya menerima `&RefCell<i32>`, tetapi tetap bisa mengubah isinya.
fn tambah(sel: &RefCell<i32>, jumlah: i32) {
    let mut nilai = sel.borrow_mut();
    *nilai += jumlah;
}

struct TreeNode {
    value: i32,
    children: RefCell<Vec<Rc<TreeNode>>>,
}

impl TreeNode {
    fn new(value: i32) -> Rc<Self> {
        Rc::new(Self {
            value,
            children: RefCell::new(Vec::new()),
        })
    }

    fn add_child(self: &Rc<Self>, child: Rc<TreeNode>) {
        self.children.borrow_mut().push(child);
    }

    fn child_count(&self) -> usize {
        self.children.borrow().len()
    }
}

fn total(node: &Rc<TreeNode>) -> i32 {
    let anak: i32 = node
        .children
        .borrow()
        .iter()
        .map(|child| total(child))
        .sum();
    node.value + anak
}

fn main() {
    println!("=== borrow dan borrow_mut ===");
    let cell = RefCell::new(5);
    {
        let a = cell.borrow();
        let b = cell.borrow();
        println!("  dua pinjaman immutable: {a} dan {b}");
        println!("  jumlah guard aktif tetap dimungkinkan saat runtime");
    }
    {
        let mut c = cell.borrow_mut();
        *c += 10;
    }
    println!("  nilai setelah borrow_mut: {}", cell.borrow());

    println!("=== Aturan dipaksa saat runtime ===");
    let terkurung = cell.borrow_mut();
    match cell.try_borrow_mut() {
        Ok(_) => println!("  ini tidak seharusnya terjadi"),
        Err(_) => println!("  borrow_mut kedua ditolak: sudah ada pinjaman aktif"),
    }
    match cell.try_borrow() {
        Ok(_) => println!("  ini juga tidak seharusnya terjadi"),
        Err(_) => println!("  borrow biasa pun ditolak selama pinjaman mutable aktif"),
    }
    drop(terkurung);
    println!(
        "  setelah guard di-drop, nilai bisa dipinjam lagi: {}",
        cell.borrow()
    );

    println!("=== Mutasi lewat reference immutable ===");
    let skor = RefCell::new(100);
    tambah(&skor, 25);
    tambah(&skor, -5);
    println!("  skor akhir: {}", skor.borrow());

    println!("=== Rc<RefCell<T>> pada pohon ===");
    let root = TreeNode::new(1);
    let kiri = TreeNode::new(2);
    let kanan = TreeNode::new(3);
    root.add_child(Rc::clone(&kiri));
    root.add_child(Rc::clone(&kanan));
    kiri.add_child(TreeNode::new(4));
    kanan.add_child(TreeNode::new(5));

    println!("  jumlah anak root: {}", root.child_count());
    println!("  jumlah anak kiri: {}", kiri.child_count());
    println!("  total seluruh nilai pohon: {}", total(&root));
    println!("  strong_count root: {}", Rc::strong_count(&root));

    println!("=== Catatan ===");
    println!("  RefCell bukan Send, jadi tidak boleh dipakai antar thread");
    println!("  pakai Mutex/RwLock bila butuh interior mutability lintas thread");
}
