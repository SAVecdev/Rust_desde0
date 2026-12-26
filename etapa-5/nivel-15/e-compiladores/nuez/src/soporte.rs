//! Lo que acompaña a todo programa compilado. Lo traduce `rustc` al enlazar.
unsafe extern "C" {
    safe fn nuez_fun_principal() -> i64;
}

#[unsafe(no_mangle)]
extern "C" fn nuez_escribe(n: i64) -> i64 {
    println!("{n}");
    0
}

fn sin_cero(b: i64) -> i64 {
    if b == 0 {
        eprintln!("fallo: división por cero");
        std::process::exit(3);
    }
    b
}

#[unsafe(no_mangle)]
extern "C" fn nuez_entre(a: i64, b: i64) -> i64 {
    a.wrapping_div(sin_cero(b))
}

#[unsafe(no_mangle)]
extern "C" fn nuez_resto(a: i64, b: i64) -> i64 {
    a.wrapping_rem(sin_cero(b))
}

fn main() {
    nuez_fun_principal();
}
