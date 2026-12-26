//! Una interrupción recoge las letras y el programa principal las trata.
#![no_std]
#![no_main]

use core::sync::atomic::{AtomicU32, AtomicUsize, Ordering};
use cortex_m::peripheral::NVIC;
use cortex_m_rt::entry;
use placa::{Interrupt, linea, serie};

/// Una cola circular para una interrupción que escribe y un programa que lee.
struct Cola {
    letras: [AtomicU32; 8],
    escribir: AtomicUsize,
    leer: AtomicUsize,
}

static COLA: Cola = Cola {
    letras: [const { AtomicU32::new(0) }; 8],
    escribir: AtomicUsize::new(0),
    leer: AtomicUsize::new(0),
};
static PERDIDAS: AtomicU32 = AtomicU32::new(0);

impl Cola {
    /// Solo la llama la interrupción.
    fn meter(&self, letra: u8) -> bool {
        let e = self.escribir.load(Ordering::Relaxed);
        if e - self.leer.load(Ordering::Acquire) == self.letras.len() {
            return false;
        }
        self.letras[e % 8].store(u32::from(letra), Ordering::Relaxed);
        self.escribir.store(e + 1, Ordering::Release); // publica la letra
        true
    }

    fn vacia(&self) -> bool {
        self.leer.load(Ordering::Relaxed) == self.escribir.load(Ordering::Acquire)
    }

    /// Solo la llama el programa principal.
    fn sacar(&self) -> Option<u8> {
        let l = self.leer.load(Ordering::Relaxed);
        if l == self.escribir.load(Ordering::Acquire) {
            return None;
        }
        let letra = self.letras[l % 8].load(Ordering::Relaxed) as u8;
        self.leer.store(l + 1, Ordering::Release); // libera el hueco
        Some(letra)
    }
}

// SAFETY: es el nombre que la tabla de interrupciones de esta placa espera.
#[unsafe(no_mangle)]
extern "C" fn UART0() {
    serie::atendida();
    while let Some(letra) = serie::leer() {
        if !COLA.meter(letra) {
            PERDIDAS.fetch_add(1, Ordering::Relaxed);
        }
    }
}

#[entry]
fn main() -> ! {
    serie::avisar_al_llegar();
    // SAFETY: la cola ya está lista y no hay ninguna sección crítica abierta.
    unsafe { NVIC::unmask(Interrupt::UART0) };
    linea!("escribe letras, y un punto para acabar");
    let mut despertares = 0;
    loop {
        cortex_m::interrupt::free(|_| {
            // Mirar y dormirse, sin que nada se cuele en medio.
            if COLA.vacia() {
                cortex_m::asm::wfi();
            }
        });
        despertares += 1;
        while let Some(letra) = COLA.sacar() {
            linea!("{} → {}", letra as char, letra.to_ascii_uppercase() as char);
            if letra == b'.' {
                linea!(
                    "{} perdidas, {} despertares",
                    PERDIDAS.load(Ordering::Relaxed),
                    despertares.min(9)
                );
                placa::terminar();
            }
        }
    }
}
