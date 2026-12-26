//! Estación de temperatura de bajo consumo.
#![no_std]
#![no_main]

use cortex_m::peripheral::NVIC;
use embassy_executor::Spawner;
use embassy_futures::select::{Either, select};
use embassy_sync::blocking_mutex::raw::CriticalSectionRawMutex;
use embassy_sync::channel::{Channel, Receiver};
use embassy_sync::signal::Signal;
use embassy_time::{Duration, Instant, Timer, with_timeout};
use embedded_hal::digital::OutputPin;
use embedded_hal::i2c::ErrorKind;
use placa::gpio::{Pata, Patas, Salida};
use placa::{Interrupt, i2c::Bus, linea, reloj, serie};
use sensor::estacion::{Alarma, Cambio, Historial, Orden, entender};
use sensor::{Temperatura, Termometro};

type Cierre = CriticalSectionRawMutex;

static LETRAS: Channel<Cierre, u8, 32> = Channel::new();
static ORDENES: Channel<Cierre, Orden, 4> = Channel::new();
/// Solo importa el último valor: ¿debe avisar la luz?
static AVISO: Signal<Cierre, bool> = Signal::new();

// SAFETY: es el nombre que la tabla de interrupciones de esta placa espera.
#[unsafe(no_mangle)]
extern "C" fn UART0() {
    serie::atendida();
    while let Some(letra) = serie::leer() {
        let _ = LETRAS.try_send(letra); // si está lleno, la letra se pierde
    }
}

/// Parpadea mientras haya alarma y, si no la hay, duerme sin despertar a nadie.
#[embassy_executor::task]
async fn luz(mut led: Pata<0, Salida>) {
    loop {
        while !AVISO.wait().await {}
        let mut alta = false;
        loop {
            alta = !alta;
            let Ok(()) = led.set_state(alta.into());
            // Termina al llegar un aviso nuevo, o sigue parpadeando a los 200 ms.
            if with_timeout(Duration::from_millis(200), AVISO.wait()).await == Ok(false) {
                break;
            }
        }
        let Ok(()) = led.set_low();
    }
}

/// Junta letras hasta el final de la línea.
#[embassy_executor::task]
async fn teclado(letras: Receiver<'static, Cierre, u8, 32>) {
    let mut linea = [0; 32];
    let mut largo = 0;
    loop {
        match letras.receive().await {
            b'\r' | b'\n' => {
                match entender(&linea[..largo.min(linea.len())]) {
                    Some(orden) => ORDENES.send(orden).await,
                    None if largo > 0 => linea!("? ver | limite GRADOS | cada SEGUNDOS | apagar"),
                    None => {}
                }
                largo = 0;
            }
            letra => {
                if let Some(hueco) = linea.get_mut(largo) {
                    *hueco = letra;
                }
                largo = (largo + 1).min(linea.len() + 1);
            }
        }
    }
}

/// Despierta el termómetro, mide y lo vuelve a dormir.
async fn medir(bus: &mut Bus) -> Result<Temperatura, ErrorKind> {
    let mut t = Termometro::nuevo(bus, 0x48)?;
    Timer::after_millis(320).await; // lo que tarda una conversión de 12 bits
    let grados = t.medir()?;
    t.dormir()?;
    Ok(grados)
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
    tareas.spawn(luz(patas.led.como_salida()).expect("solo se lanza una vez"));
    tareas.spawn(teclado(LETRAS.receiver()).expect("solo se lanza una vez"));

    let mut bus = Bus::nuevo();
    let mut historial = Historial::<16>::nuevo();
    let mut alarma = Alarma::nueva(Temperatura(28_000), 1_000);
    let mut cada = Duration::from_secs(2);
    let mut proxima = Instant::now();
    linea!("estación en marcha");
    loop {
        match select(ORDENES.receive(), Timer::at(proxima)).await {
            Either::First(Orden::Ver) => match (historial.media(), historial.extremos()) {
                (Some(media), Some((minima, maxima))) => {
                    linea!("media {media}, entre {minima} y {maxima}")
                }
                _ => linea!("aún no hay medidas"),
            },
            Either::First(Orden::Limite(limite)) => {
                alarma.limite = limite;
                linea!("límite {limite}");
            }
            Either::First(Orden::Cada { segundos }) => {
                cada = Duration::from_secs(segundos.into());
                proxima = Instant::now();
                linea!("mediré cada {segundos} s");
            }
            Either::First(Orden::Apagar) => {
                linea!("hasta luego");
                placa::terminar();
            }
            Either::Second(()) => {
                proxima += cada; // desde la hora prevista: no acumula retraso
                match medir(&mut bus).await {
                    Ok(grados) => {
                        historial.anotar(grados);
                        linea!("{grados}");
                        match alarma.revisar(grados) {
                            Cambio::Salta => {
                                linea!("ALARMA: más de {}", alarma.limite);
                                AVISO.signal(true);
                            }
                            Cambio::Calla => {
                                linea!("vuelve la calma");
                                AVISO.signal(false);
                            }
                            Cambio::Ninguno => {}
                        }
                    }
                    Err(e) => linea!("el termómetro no contesta: {e}"),
                }
            }
        }
    }
}
