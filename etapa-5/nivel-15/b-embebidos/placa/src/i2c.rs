//! El bus I2C número 0, con el trait que entienden los controladores.

use crate::registro::Registro;
use embedded_hal::i2c::{ErrorKind, ErrorType, I2c, NoAcknowledgeSource, Operation};

const I2C0: usize = 0x4002_0000;
// SAFETY: direcciones de la hoja de datos del LM3S6965, capítulos 5 y 15.
const RELOJ_I2C: Registro = unsafe { Registro::en(0x400F_E104) };
const DIRECCION: Registro = unsafe { Registro::en(I2C0) };
const MANDO: Registro = unsafe { Registro::en(I2C0 + 0x04) };
const DATOS: Registro = unsafe { Registro::en(I2C0 + 0x08) };
const RITMO: Registro = unsafe { Registro::en(I2C0 + 0x0C) };
const MODO: Registro = unsafe { Registro::en(I2C0 + 0x20) };

const SEGUIR: u32 = 1;
const EMPEZAR: u32 = 2;
const PARAR: u32 = 4;
const CONTESTAR: u32 = 8;
const OCUPADO: u32 = 1;
const ERROR: u32 = 2;

/// El bus. Solo debería existir uno.
pub struct Bus(());

impl Bus {
    pub fn nuevo() -> Self {
        RELOJ_I2C.encender(1 << 12);
        MODO.escribir(0x10); // esta placa manda, las demás contestan
        RITMO.escribir(5); // unos 100 kHz
        Self(())
    }

    fn orden(&mut self, bits: u32) -> Result<(), ErrorKind> {
        MANDO.escribir(bits);
        while MANDO.leer() & OCUPADO != 0 {}
        if MANDO.leer() & ERROR != 0 {
            MANDO.escribir(PARAR);
            return Err(ErrorKind::NoAcknowledge(NoAcknowledgeSource::Unknown));
        }
        Ok(())
    }
}

impl Default for Bus {
    fn default() -> Self {
        Self::nuevo()
    }
}

impl ErrorType for Bus {
    type Error = ErrorKind;
}

impl I2c for Bus {
    fn transaction(&mut self, direccion: u8, pasos: &mut [Operation<'_>]) -> Result<(), ErrorKind> {
        for paso in pasos {
            let (leer, largo) = match paso {
                Operation::Read(b) => (1, b.len()),
                Operation::Write(b) => (0, b.len()),
            };
            DIRECCION.escribir(u32::from(direccion) << 1 | leer);
            for n in 0..largo {
                let mut bits = SEGUIR;
                bits |= if n == 0 { EMPEZAR } else { 0 };
                // En una placa real, entre dos pasos se vuelve a empezar sin parar.
                // QEMU no lo imita, y este termómetro admite la parada.
                bits |= if n + 1 == largo { PARAR } else { 0 };
                match paso {
                    Operation::Write(b) => {
                        DATOS.escribir(u32::from(b[n]));
                        self.orden(bits)?;
                    }
                    Operation::Read(b) => {
                        bits |= if n + 1 < largo { CONTESTAR } else { 0 };
                        self.orden(bits)?;
                        b[n] = DATOS.leer() as u8;
                    }
                }
            }
        }
        Ok(())
    }
}
