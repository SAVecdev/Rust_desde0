#![no_std]
#![no_main]

use core::arch::asm;
use nucleo::trampa::{self, Causa, Marco};
use nucleo::{entrada, linea};

entrada!(principal);

fn principal() {
    trampa::instalar(perdonar);

    linea!("1. una pausa");
    // SAFETY: el manejador salta la instrucción y no cambia nada más.
    unsafe { asm!("ebreak") };

    linea!("2. una instrucción que no existe");
    // SAFETY: igual que antes.
    unsafe { asm!(".4byte 0xffffffff") };

    linea!("3. leer donde no hay memoria");
    let valor: usize;
    // SAFETY: el manejador deja el registro como estaba.
    unsafe { asm!("ld {v}, 0({d})", v = inout(reg) 7usize => valor, d = in(reg) 0x40usize) };
    linea!("   el registro sigue valiendo {valor}");

    linea!("4. y seguimos vivos");
    trampa::instalar(trampa::contar_y_apagar);
    // SAFETY: ninguna. Queremos ver cómo acaba.
    unsafe { (0x40 as *mut u8).write_volatile(1) };
    linea!("esto no se escribe nunca");
}

/// Cuenta lo ocurrido y sigue en la instrucción siguiente.
fn perdonar(causa: Causa, marco: &mut Marco) {
    linea!("   trampa: {causa}");
    // SAFETY: `pc` señala la instrucción que ha fallado.
    let primer_byte = unsafe { (marco.pc as *const u8).read() };
    // Los dos primeros bits dicen si ocupa 2 o 4 bytes.
    marco.pc += if primer_byte & 0b11 == 0b11 { 4 } else { 2 };
}
