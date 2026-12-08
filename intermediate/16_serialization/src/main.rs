// Lesson serialization: serde derive, serde_json, rename, dan Optional Field
//
// Apa yang dipelajari:
// - Menurunkan `Serialize` dan `Deserialize` dengan `#[derive(...)]`
// - Mengubah struct menjadi JSON (`to_string`, `to_string_pretty`)
// - Membaca JSON menjadi struct dengan `from_str`
// - Mengatur nama field (`rename`) dan field opsional (`Option` + `default`)
//
// Output yang diharapkan:
// - JSON ringkas dan JSON rapi dari satu struct
// - Struct hasil parsing JSON dengan nama field yang di-rename
// - Field opsional yang hilang tetap aman berkat `default`
// - Round-trip struct bersarang dan contoh error parsing

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, PartialEq)]
struct User {
    id: u32,
    #[serde(rename = "fullName")]
    full_name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    email: Option<String>,
    #[serde(default)]
    active: bool,
}

#[derive(Serialize, Deserialize, Debug, PartialEq)]
struct Team {
    name: String,
    members: Vec<User>,
}

fn main() {
    let user = User {
        id: 1,
        full_name: String::from("Rina Putri"),
        email: Some(String::from("rina@example.com")),
        active: true,
    };

    println!("=== Serialize ke JSON ringkas ===");
    let ringkas = serde_json::to_string(&user).expect("serialisasi berhasil");
    println!("  {ringkas}");

    println!("=== Serialize ke JSON rapi ===");
    let rapi = serde_json::to_string_pretty(&user).expect("serialisasi berhasil");
    println!("{rapi}");

    println!("=== Deserialize dengan field hasil rename ===");
    let json_masuk =
        r#"{"id":2,"fullName":"Budi Santoso","email":"budi@example.com","active":true}"#;
    let parsed: User = serde_json::from_str(json_masuk).expect("JSON valid");
    println!("  id        : {}", parsed.id);
    println!("  full_name : {}", parsed.full_name);
    println!("  email     : {:?}", parsed.email);
    println!("  aktif     : {}", parsed.active);

    println!("=== Field opsional yang hilang ===");
    let tanpa_email = r#"{"id":3,"fullName":"Candra"}"#;
    let parsed: User = serde_json::from_str(tanpa_email).expect("default mengisi field kosong");
    println!("  email   : {:?}", parsed.email);
    println!("  aktif   : {} (default bool = false)", parsed.active);

    println!("=== skip_serializing_if ===");
    let tanpa_kontak = User {
        id: 4,
        full_name: String::from("Dewi"),
        email: None,
        active: false,
    };
    println!("  {}", serde_json::to_string(&tanpa_kontak).unwrap());
    println!("  field `email` tidak muncul karena nilainya None");

    println!("=== Struct bersarang dan round-trip ===");
    let team = Team {
        name: String::from("Tim Rust"),
        members: vec![user, parsed],
    };
    let team_json = serde_json::to_string_pretty(&team).expect("serialisasi tim");
    println!("{team_json}");
    let team_lagi: Team = serde_json::from_str(&team_json).expect("deserialisasi tim");
    println!("  round-trip sama? {}", team == team_lagi);
    println!("  jumlah anggota: {}", team_lagi.members.len());

    println!("=== Menangani error parsing ===");
    match serde_json::from_str::<User>(r#"{"id":"bukan angka","fullName":"Eka"}"#) {
        Ok(_) => println!("  seharusnya tidak berhasil"),
        Err(error) => println!("  gagal sesuai harapan: {error}"),
    }

    println!("=== Catatan ===");
    println!("  serde menangani pemetaan field, serde_json menangani format teks");
    println!("  `default` membuat field lama tetap kompatibel saat JSON berubah");
}
