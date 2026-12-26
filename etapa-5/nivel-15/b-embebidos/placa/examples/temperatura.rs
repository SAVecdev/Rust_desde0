//! El controlador del termómetro, probado en el ordenador, ahora en la placa.
#![no_std]
#![no_main]

use cortex_m_rt::entry;
use placa::i2c::Bus;
use placa::linea;
use sensor::Termometro;

#[entry]
fn main() -> ! {
    match Termometro::nuevo(Bus::nuevo(), 0x48).and_then(|mut t| t.medir()) {
        Ok(grados) => linea!("en 0x48 hay un termómetro: {grados}"),
        Err(e) => linea!("en 0x48: {e}"),
    }
    match Termometro::nuevo(Bus::nuevo(), 0x49) {
        Ok(_) => linea!("en 0x49 contesta alguien"),
        Err(e) => linea!("en 0x49: {e}"),
    }
    placa::terminar()
}
