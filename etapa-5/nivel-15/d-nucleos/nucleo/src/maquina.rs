//! Lo que solo se puede hacer con instrucciones especiales o mandos de la placa.
use core::arch::asm;

const APAGADOR: *mut u32 = 0x0010_0000 as *mut u32;

/// Apaga la máquina. QEMU termina con ese código, y así `cargo test` se entera.
pub fn apagar(codigo: u16) -> ! {
    let orden = match codigo {
        0 => 0x5555,
        n => 0x3333 | u32::from(n) << 16,
    };
    // SAFETY: esa dirección es el apagador de la máquina `virt`.
    unsafe { APAGADOR.write_volatile(orden) };
    loop {
        esperar();
    }
}

/// Duerme el procesador hasta la próxima interrupción.
pub fn esperar() {
    // SAFETY: `wfi` no toca la memoria.
    unsafe { asm!("wfi", options(nomem, nostack)) };
}

/// Deja que los programas sin privilegios usen toda la memoria **que diga su
/// tabla de páginas**. Sin esto, el procesador no les permite ni empezar.
pub fn permitir_usuarios() {
    const TODO: usize = usize::MAX >> 10;
    const LEER_ESCRIBIR_EJECUTAR: usize = 0x1f;
    // SAFETY: no quita permisos a nadie, y el núcleo los tiene siempre.
    unsafe {
        asm!("csrw pmpaddr0, {}", "csrw pmpcfg0, {}", in(reg) TODO, in(reg) LEER_ESCRIBIR_EJECUTAR);
    }
}

const MIE: usize = 1 << 3;

pub fn con_interrupciones() {
    // SAFETY: las trampas ya están instaladas: `entrada!` lo hace antes de nada.
    unsafe { asm!("csrs mstatus, {}", in(reg) MIE) };
}

/// Apaga las interrupciones y dice si estaban encendidas.
pub fn sin_interrupciones() -> bool {
    let antes: usize;
    // SAFETY: apagarlas nunca rompe nada.
    unsafe { asm!("csrrc {}, mstatus, {}", out(reg) antes, in(reg) MIE) };
    antes & MIE != 0
}
