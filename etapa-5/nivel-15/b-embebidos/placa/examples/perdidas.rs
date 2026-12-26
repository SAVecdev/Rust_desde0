//! Dos que suman en el mismo contador, y cómo se pierde la cuenta.
#![no_std]
#![no_main]

use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use cortex_m::asm::delay;
use cortex_m::peripheral::NVIC;
use cortex_m_rt::entry;
use placa::{Interrupt, linea, reloj};

static MAL: AtomicU32 = AtomicU32::new(0);
static BIEN: AtomicU32 = AtomicU32::new(0);

/// Leer, pensar y escribir, en tres pasos. Entre ellos cabe una interrupción.
fn sumar_en_tres_pasos(contador: &AtomicU32) {
    let leido = contador.load(Relaxed);
    delay(20);
    contador.store(leido + 1, Relaxed);
}

// SAFETY: es el nombre que la tabla de interrupciones de esta placa espera.
#[unsafe(no_mangle)]
extern "C" fn GPIOF() {
    sumar_en_tres_pasos(&MAL);
    sumar_en_tres_pasos(&BIEN);
}

#[entry]
fn main() -> ! {
    // SAFETY: los contadores son atómicos y no dependen de ninguna sección crítica.
    unsafe { NVIC::unmask(Interrupt::GPIOF) };
    if let Some(p) = cortex_m::Peripherals::take() {
        reloj::arrancar(p.SYST);
    }
    for n in 0..1000 {
        if n % 10 == 0 {
            // Alguien llama a la puerta justo entre la lectura y la escritura.
            let leido = MAL.load(Relaxed);
            NVIC::pend(Interrupt::GPIOF);
            cortex_m::asm::isb();
            MAL.store(leido + 1, Relaxed);
        } else {
            sumar_en_tres_pasos(&MAL);
        }
        critical_section::with(|_| sumar_en_tres_pasos(&BIEN));
    }
    linea!("deberían ser 1100");
    linea!("sin proteger: {}", MAL.load(Relaxed));
    linea!("protegido:    {}", BIEN.load(Relaxed));
    placa::terminar()
}
