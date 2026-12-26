#![allow(dead_code)]

struct Suelto {
    a: u8,
    b: u32,
    c: u8,
}

#[repr(C)]
struct EnOrden {
    a: u8,
    b: u32,
    c: u8,
}

enum Mensaje {
    Nada,
    Numero(u32),
    Texto(String),
}

fn medir<T>(nombre: &str) {
    println!(
        "{nombre:<18} {:>3} bytes, alineado a {}",
        size_of::<T>(),
        align_of::<T>()
    );
}

fn main() {
    medir::<Suelto>("Suelto");
    medir::<EnOrden>("EnOrden");
    medir::<Mensaje>("Mensaje");
    medir::<String>("String");
    medir::<Box<u8>>("Box<u8>");
    medir::<Option<Box<u8>>>("Option<Box<u8>>");
    medir::<Option<u32>>("Option<u32>");
    medir::<Option<char>>("Option<char>");
    medir::<()>("()");
    medir::<&u8>("&u8");
    medir::<&str>("&str");
    medir::<&dyn Fn()>("&dyn Fn()");
}
