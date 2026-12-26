//! El mismo parpadeo, con tipos que guardan las reglas.
#![no_std]
#![no_main]

use cortex_m_rt::entry;
use embedded_hal::digital::{OutputPin, StatefulOutputPin};
use placa::gpio::Patas;
use placa::linea;

/// No sabe en qué placa está.
fn parpadear<L: OutputPin>(led: &mut L, veces: u32) -> Result<(), L::Error> {
    for _ in 0..veces {
        led.set_high()?;
        cortex_m::asm::delay(100_000);
        led.set_low()?;
        cortex_m::asm::delay(100_000);
    }
    Ok(())
}

#[entry]
fn main() -> ! {
    let Some(patas) = Patas::tomar() else {
        placa::terminar()
    };
    let mut led = patas.led.como_salida();
    let Ok(()) = parpadear(&mut led, 3);
    let Ok(alta) = led.is_set_high();
    linea!("tras parpadear, ¿encendida? {alta}");
    linea!("¿hay otras patas para mí? {}", Patas::tomar().is_some());
    placa::terminar()
}
