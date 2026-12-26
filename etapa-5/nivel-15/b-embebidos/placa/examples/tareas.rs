//! Tres tareas a la vez, sin sistema operativo ni memoria dinámica.
#![no_std]
#![no_main]

use cortex_m::peripheral::NVIC;
use embassy_executor::Spawner;
use embassy_futures::select::{Either, select};
use embassy_sync::blocking_mutex::raw::CriticalSectionRawMutex;
use embassy_sync::channel::Channel;
use embassy_time::{Duration, Instant, Ticker, Timer};
use embedded_hal::digital::StatefulOutputPin;
use placa::gpio::{Pata, Patas, Salida};
use placa::{Interrupt, i2c::Bus, linea, reloj, serie};
use sensor::Termometro;

static LETRAS: Channel<CriticalSectionRawMutex, u8, 8> = Channel::new();

// SAFETY: es el nombre que la tabla de interrupciones de esta placa espera.
#[unsafe(no_mangle)]
extern "C" fn UART0() {
    serie::atendida();
    while let Some(letra) = serie::leer() {
        let _ = LETRAS.try_send(letra); // si está lleno, la letra se pierde
    }
}

#[embassy_executor::task]
async fn parpadear(mut led: Pata<0, Salida>) {
    loop {
        let Ok(()) = led.toggle();
        Timer::after_millis(300).await;
    }
}

#[embassy_executor::task]
async fn medir(mut termometro: Termometro<Bus>) {
    let mut ritmo = Ticker::every(Duration::from_secs(1));
    loop {
        ritmo.next().await;
        match termometro.medir() {
            Ok(grados) => linea!(
                "[{:>4} ms] {grados}",
                Instant::now().as_millis() / 100 * 100
            ),
            Err(e) => linea!("sin medida: {e}"),
        }
    }
}

#[embassy_executor::main]
async fn main(tareas: Spawner) {
    let (Some(p), Some(patas)) = (cortex_m::Peripherals::take(), Patas::tomar()) else {
        return;
    };
    reloj::arrancar(p.SYST);
    serie::avisar_al_llegar();
    // SAFETY: el canal ya está listo y no hay ninguna sección crítica abierta.
    unsafe { NVIC::unmask(Interrupt::UART0) };

    tareas.spawn(parpadear(patas.led.como_salida()).expect("solo se lanza una vez"));
    if let Ok(t) = Termometro::nuevo(Bus::nuevo(), 0x48) {
        tareas.spawn(medir(t).expect("solo se lanza una vez"));
    }
    loop {
        match select(LETRAS.receive(), Timer::after_millis(2500)).await {
            Either::First(b'q') => {
                linea!("adiós");
                placa::terminar();
            }
            Either::First(letra) => linea!("has pulsado {}", letra as char),
            Either::Second(()) => linea!("¿sigues ahí?"),
        }
    }
}
