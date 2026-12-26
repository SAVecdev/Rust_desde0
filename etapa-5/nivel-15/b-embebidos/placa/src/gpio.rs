//! Las patas del puerto F. El tipo de cada pata dice para qué sirve ahora.

use crate::registro::Registro;
use core::convert::Infallible;
use core::marker::PhantomData;
use core::sync::atomic::{AtomicBool, Ordering};
use embedded_hal::digital::{ErrorType, InputPin, OutputPin, StatefulOutputPin};

const PUERTO_F: usize = 0x4002_5000;
// SAFETY: direcciones de la hoja de datos del LM3S6965, capítulos 5 y 9.
const RELOJ_GPIO: Registro = unsafe { Registro::en(0x400F_E108) };
const DIRECCION: Registro = unsafe { Registro::en(PUERTO_F + 0x400) };
const ACTIVAR: Registro = unsafe { Registro::en(PUERTO_F + 0x51C) };

pub struct SinConfigurar;
pub struct Entrada;
pub struct Salida;

/// La pata `N` del puerto F en el modo `M`. Es única: no se puede copiar.
pub struct Pata<const N: u8, M> {
    _modo: PhantomData<M>,
}

/// Las patas que usa el libro.
pub struct Patas {
    pub led: Pata<0, SinConfigurar>,
    pub boton: Pata<1, SinConfigurar>,
}

static TOMADAS: AtomicBool = AtomicBool::new(false);

impl Patas {
    /// Entrega las patas la primera vez, y `None` a partir de entonces.
    pub fn tomar() -> Option<Self> {
        let antes = critical_section::with(|_| {
            let antes = TOMADAS.load(Ordering::Relaxed);
            TOMADAS.store(true, Ordering::Relaxed);
            antes
        });
        if antes {
            return None;
        }
        RELOJ_GPIO.encender(1 << 5); // da corriente al puerto F
        Some(Self {
            led: Pata { _modo: PhantomData },
            boton: Pata { _modo: PhantomData },
        })
    }
}

impl<const N: u8, M> Pata<N, M> {
    /// Leer o escribir en esta dirección afecta solo a la pata N.
    fn datos() -> Registro {
        // SAFETY: el puerto usa los bits 2 a 9 de la dirección como máscara.
        unsafe { Registro::en(PUERTO_F + ((1 << N) << 2)) }
    }

    pub fn como_salida(self) -> Pata<N, Salida> {
        DIRECCION.encender(1 << N);
        ACTIVAR.encender(1 << N);
        Pata { _modo: PhantomData }
    }

    pub fn como_entrada(self) -> Pata<N, Entrada> {
        DIRECCION.apagar(1 << N);
        ACTIVAR.encender(1 << N);
        Pata { _modo: PhantomData }
    }
}

impl<const N: u8, M> ErrorType for Pata<N, M> {
    type Error = Infallible;
}

impl<const N: u8> OutputPin for Pata<N, Salida> {
    fn set_high(&mut self) -> Result<(), Infallible> {
        Self::datos().escribir(1 << N);
        Ok(())
    }

    fn set_low(&mut self) -> Result<(), Infallible> {
        Self::datos().escribir(0);
        Ok(())
    }
}

impl<const N: u8> StatefulOutputPin for Pata<N, Salida> {
    fn is_set_high(&mut self) -> Result<bool, Infallible> {
        Ok(Self::datos().leer() != 0)
    }

    fn is_set_low(&mut self) -> Result<bool, Infallible> {
        self.is_set_high().map(|alta| !alta)
    }
}

impl<const N: u8> InputPin for Pata<N, Entrada> {
    fn is_high(&mut self) -> Result<bool, Infallible> {
        Ok(Self::datos().leer() != 0)
    }

    fn is_low(&mut self) -> Result<bool, Infallible> {
        self.is_high().map(|alta| !alta)
    }
}
