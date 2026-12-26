use std::arch::asm;

/// Suma y dice si se ha desbordado, usando el acarreo del procesador.
#[cfg(target_arch = "x86_64")]
fn sumar(a: u64, b: u64) -> (u64, bool) {
    let total: u64;
    let acarreo: u8;
    // SAFETY: solo toca los registros declarados. No usa memoria ni pila.
    unsafe {
        asm!(
            "add {total}, {b}",
            "setc {acarreo}",
            total = inout(reg) a => total,
            b = in(reg) b,
            acarreo = lateout(reg_byte) acarreo,
            options(pure, nomem, nostack),
        );
    }
    (total, acarreo != 0)
}

/// En los demás procesadores, la versión de la biblioteca.
#[cfg(not(target_arch = "x86_64"))]
fn sumar(a: u64, b: u64) -> (u64, bool) {
    a.overflowing_add(b)
}

fn main() {
    println!("{:?}", sumar(2, 3));
    println!("{:?}", sumar(u64::MAX, 2));
    for a in [0, 1, u64::MAX / 2, u64::MAX] {
        for b in [0, 1, u64::MAX / 2 + 1, u64::MAX] {
            assert_eq!(sumar(a, b), a.overflowing_add(b));
        }
    }
    println!("coincide con la biblioteca");
}
