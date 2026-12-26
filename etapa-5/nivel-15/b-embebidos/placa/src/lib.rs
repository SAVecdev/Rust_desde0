//! Lo que hace falta para usar una placa LM3S6965 sin sistema operativo.
#![no_std]

pub mod gpio;
pub mod i2c;
pub mod registro;
pub mod reloj;
pub mod serie;

// Tabla de interrupciones de este microcontrolador y manejador de pánico.
pub use lm3s6965::Interrupt;
use panic_semihosting as _;

/// Apaga la placa emulada. En una real, `cargo run` seguiría hasta Ctrl+C.
pub fn terminar() -> ! {
    loop {
        cortex_m_semihosting::debug::exit(cortex_m_semihosting::debug::EXIT_SUCCESS);
    }
}
