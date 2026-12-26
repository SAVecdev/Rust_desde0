//! Cuánto tarda en atenderse una interrupción, y quién la retrasa.
#![no_std]
#![no_main]

use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use cortex_m::asm;
use cortex_m::peripheral::{NVIC, SYST};
use cortex_m_rt::entry;
use placa::{Interrupt, linea, reloj};

static LLEGADA: AtomicU32 = AtomicU32::new(0);

// SAFETY: es el nombre que la tabla de interrupciones de esta placa espera.
#[unsafe(no_mangle)]
extern "C" fn GPIOF() {
    LLEGADA.store(SYST::get_current(), Relaxed);
}

/// Ciclos entre dos lecturas del contador, que cuenta hacia atrás y da la vuelta.
fn ciclos(antes: u32, despues: u32) -> u32 {
    let vuelta = reloj::CICLOS_POR_SEGUNDO / 1000;
    (antes + vuelta - despues) % vuelta
}

fn medir(retraso: u32) -> u32 {
    let mut peor = 0;
    for _ in 0..200 {
        let antes = critical_section::with(|_| {
            let antes = SYST::get_current();
            NVIC::pend(Interrupt::GPIOF);
            asm::delay(retraso); // la interrupción espera fuera
            antes
        });
        asm::isb();
        peor = peor.max(ciclos(antes, LLEGADA.load(Relaxed)));
    }
    peor
}

#[entry]
fn main() -> ! {
    // SAFETY: el manejador solo usa un atómico.
    unsafe { NVIC::unmask(Interrupt::GPIOF) };
    if let Some(p) = cortex_m::Peripherals::take() {
        reloj::arrancar(p.SYST);
    }
    for retraso in [1, 1000, 5000] {
        linea!(
            "sección crítica de unos {retraso:>4} ciclos: peor espera {:>5}",
            medir(retraso)
        );
    }
    placa::terminar()
}
