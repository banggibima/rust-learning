// Lesson dynamic_dispatch: Dynamic Dispatch
//
// Apa yang dipelajari:
// - Perbedaan dyn Trait (vtable, runtime) dengan enum dispatch (match, compile time)
// - Konsekuensi ukuran dan fleksibilitas masing-masing pendekatan
// - Cara trait object memanggil method lewat vtable
//
// Output yang diharapkan: hasil pengiriman notifikasi yang sama dari dua
// pendekatan, plus perbandingan ukuran tipe.

trait Notifier {
    fn channel(&self) -> &str;
    fn send(&self, message: &str) -> String;

    fn label(&self) -> String {
        format!("[{}]", self.channel())
    }
}

struct Email {
    address: String,
}

struct Sms {
    number: String,
}

struct Push {
    device: String,
}

impl Notifier for Email {
    fn channel(&self) -> &str {
        "email"
    }

    fn send(&self, message: &str) -> String {
        format!("ke {}: {message}", self.address)
    }
}

impl Notifier for Sms {
    fn channel(&self) -> &str {
        "sms"
    }

    fn send(&self, message: &str) -> String {
        format!("ke {}: {message}", self.number)
    }
}

impl Notifier for Push {
    fn channel(&self) -> &str {
        "push"
    }

    fn send(&self, message: &str) -> String {
        format!("ke {}: {message}", self.device)
    }
}

// Enum dispatch: semua varian diketahui saat compile time.
enum Channel {
    Email(String),
    Sms(String),
    Push(String),
}

impl Channel {
    fn send(&self, message: &str) -> String {
        match self {
            Channel::Email(address) => format!("email ke {address}: {message}"),
            Channel::Sms(number) => format!("sms ke {number}: {message}"),
            Channel::Push(device) => format!("push ke {device}: {message}"),
        }
    }

    fn kind(&self) -> &'static str {
        match self {
            Channel::Email(_) => "email",
            Channel::Sms(_) => "sms",
            Channel::Push(_) => "push",
        }
    }
}

// Dynamic dispatch: tipe konkret dipilih saat runtime lewat vtable.
fn dispatch_dyn(notifiers: &[Box<dyn Notifier>], message: &str) {
    for notifier in notifiers {
        println!(
            "  {} {} -> {}",
            notifier.label(),
            notifier.channel(),
            notifier.send(message)
        );
    }
}

fn dispatch_enum(channels: &[Channel], message: &str) {
    for channel in channels {
        println!(
            "  [{}] {} -> {}",
            channel.kind(),
            channel.kind(),
            channel.send(message)
        );
    }
}

// Fungsi kecil yang memanggil method lewat dyn: titik masuk vtable.
fn call_one(notifier: &dyn Notifier) -> String {
    notifier.send("ping")
}

fn main() {
    println!("=== dyn Trait: Vec<Box<dyn Notifier>> ===");
    let notifiers: Vec<Box<dyn Notifier>> = vec![
        Box::new(Email {
            address: String::from("budi@example.test"),
        }),
        Box::new(Sms {
            number: String::from("+62-812-0000"),
        }),
        Box::new(Push {
            device: String::from("phone-01"),
        }),
    ];
    dispatch_dyn(&notifiers, "deploy selesai");

    println!("=== enum dispatch ===");
    let channels = vec![
        Channel::Email(String::from("sari@example.test")),
        Channel::Sms(String::from("+62-813-1111")),
        Channel::Push(String::from("tablet-02")),
    ];
    dispatch_enum(&channels, "deploy selesai");

    println!("=== satu pemanggilan lewat &dyn ===");
    println!("  hasil: {}", call_one(notifiers[1].as_ref()));

    println!("=== perbandingan ukuran ===");
    println!(
        "  Box<Email>          = {} byte (data saja)",
        std::mem::size_of::<Box<Email>>()
    );
    println!(
        "  Box<dyn Notifier>   = {} byte (data + vtable)",
        std::mem::size_of::<Box<dyn Notifier>>()
    );
    println!(
        "  &dyn Notifier       = {} byte (fat pointer)",
        std::mem::size_of::<&dyn Notifier>()
    );
    println!(
        "  Channel (enum)      = {} byte (varian terbesar + tag)",
        std::mem::size_of::<Channel>()
    );

    println!("=== selesai ===");
}
