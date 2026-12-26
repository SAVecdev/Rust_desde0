//! Un núcleo mínimo para la máquina `virt` de QEMU, con procesador RISC-V de 64 bits.
#![no_std]

extern crate alloc;

pub mod arranque;
pub mod consola;
pub mod exclusiva;
pub mod maquina;
pub mod monton;
pub mod paginas;
pub mod reloj;
pub mod tareas;
pub mod trampa;
pub mod usuario;

/// Si algo entra en pánico, lo contamos y apagamos la máquina con un código de error.
#[panic_handler]
fn panico(info: &core::panic::PanicInfo) -> ! {
    maquina::sin_interrupciones();
    linea!("\nPÁNICO DEL NÚCLEO: {info}");
    maquina::apagar(1)
}
