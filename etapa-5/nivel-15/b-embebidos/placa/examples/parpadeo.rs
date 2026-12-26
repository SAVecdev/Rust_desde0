//! El primer programa: una luz, sin ninguna ayuda.
#![no_std]
#![no_main]

use core::ptr::{read_volatile, write_volatile};
use cortex_m_rt::entry;
use placa::linea;

const RELOJ_GPIO: *mut u32 = 0x400F_E108 as *mut u32;
const PUERTO_F_DIRECCION: *mut u32 = 0x4002_5400 as *mut u32;
const PUERTO_F_ACTIVAR: *mut u32 = 0x4002_551C as *mut u32;
/// Esta dirección solo afecta a la pata 0, donde está el LED.
const PUERTO_F_LED: *mut u32 = 0x4002_5004 as *mut u32;

#[entry]
fn main() -> ! {
    // SAFETY: son registros de esta placa, según su hoja de datos, y nadie
    // más los usa en este programa.
    unsafe {
        write_volatile(RELOJ_GPIO, 1 << 5); // 1. dar corriente al puerto F
        write_volatile(PUERTO_F_DIRECCION, 1); // 2. la pata 0 es una salida
        write_volatile(PUERTO_F_ACTIVAR, 1); // 3. conectarla
    }
    for vuelta in 0..6 {
        // SAFETY: igual que arriba.
        let encendida = unsafe {
            write_volatile(PUERTO_F_LED, vuelta % 2); // 4. encender o apagar
            read_volatile(PUERTO_F_LED)
        };
        linea!(
            "{}",
            if encendida == 1 {
                "● encendida"
            } else {
                "○ apagada"
            }
        );
        cortex_m::asm::delay(1_000_000); // 5. perder el tiempo
    }
    placa::terminar()
}
