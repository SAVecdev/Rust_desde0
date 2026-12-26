//! El reloj de la máquina: cuenta diez millones de pasos por segundo.
use core::arch::asm;

const AHORA: *const u64 = 0x0200_bff8 as *const u64;
const ALARMA: *mut u64 = 0x0200_4000 as *mut u64;
const PASOS_POR_MS: u64 = 10_000;

/// Milisegundos desde que se encendió.
pub fn ms() -> u64 {
    // SAFETY: es el contador de la máquina `virt`, y es de solo lectura.
    unsafe { AHORA.read_volatile() / PASOS_POR_MS }
}

/// Pide una interrupción para dentro de `ms` milisegundos. Anula la anterior.
pub fn alarma(ms: u64) {
    // SAFETY: son el contador y la alarma del procesador 0. El bit 7 de `mie`
    // permite las interrupciones del reloj.
    unsafe {
        ALARMA.write_volatile(AHORA.read_volatile() + ms * PASOS_POR_MS);
        asm!("csrs mie, {}", in(reg) 1 << 7);
    }
}
