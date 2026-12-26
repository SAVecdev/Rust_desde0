//! El núcleo más pequeño posible: sin biblioteca, sin nada.
#![no_std]
#![no_main]

use core::arch::naked_asm;

const PUERTO_SERIE: *mut u8 = 0x1000_0000 as *mut u8;
const APAGADOR: *mut u32 = 0x0010_0000 as *mut u32;

/// La primera instrucción. Todavía no hay pila, así que no puede ser Rust normal.
#[unsafe(no_mangle)]
#[unsafe(naked)]
#[unsafe(link_section = ".arranque")]
extern "C" fn _arranque() -> ! {
    naked_asm!("la sp, _pila_nucleo", "j {principal}", principal = sym principal)
}

extern "C" fn principal() -> ! {
    for letra in *b"Hola desde el metal\n" {
        // SAFETY: es el registro de datos del puerto serie de la máquina `virt`.
        unsafe { PUERTO_SERIE.write_volatile(letra) };
    }
    // SAFETY: es el apagador de la máquina `virt`.
    unsafe { APAGADOR.write_volatile(0x5555) };
    loop {
        core::hint::spin_loop();
    }
}

#[panic_handler]
fn panico(_: &core::panic::PanicInfo) -> ! {
    loop {
        core::hint::spin_loop();
    }
}
