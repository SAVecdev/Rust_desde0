#![no_std]
#![no_main]

use nucleo::{consola::CONSOLA, entrada, escribe, linea, maquina, reloj};

entrada!(principal);

fn principal() {
    let modo: usize;
    // SAFETY: leer este registro no cambia nada. Los dos bits de arriba dicen el tamaño.
    unsafe { core::arch::asm!("csrr {}, misa", out(reg) modo) };
    linea!("procesador de {} bits", 16 << (modo >> 62));
    linea!("encendido hace {} ms", reloj::ms());
    linea!("escribe algo, y un punto para acabar");
    loop {
        // Preguntamos sin parar. En el capítulo D5 nos avisarán.
        let Some(tecla) = CONSOLA.con(|c| c.tecla()) else {
            continue;
        };
        escribe!("{}", char::from(tecla).to_ascii_uppercase());
        if tecla == b'.' {
            break;
        }
    }
    linea!();
    maquina::apagar(0);
}
