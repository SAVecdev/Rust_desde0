/// Lee un número de la dirección que le den.
#[inline(never)]
fn leer(p: *const u32) -> u32 {
    // SAFETY: falsa. `p` no apunta a nada. Es el fallo que vamos a investigar.
    unsafe { p.read_volatile() }
}

/// Confunde una etiqueta con una dirección.
fn preparar(n: usize) -> u32 {
    let etiqueta = n * 2;
    leer(etiqueta as *const u32)
}

fn main() {
    if std::env::args().nth(1).as_deref() == Some("caer") {
        println!("{}", preparar(20));
    } else {
        println!("ejecútame con `caer`");
    }
}
