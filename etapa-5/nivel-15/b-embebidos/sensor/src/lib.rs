//! Controlador del termómetro TMP105 y de sus parientes con los mismos registros.
//!
//! Solo conoce el trait [`I2c`], así que funciona en cualquier placa y también
//! en tu ordenador, con un bus de mentira.
#![cfg_attr(not(test), no_std)]

pub mod estacion;

use embedded_hal::i2c::I2c;

const TEMPERATURA: u8 = 0;
const CONFIGURACION: u8 = 1;
/// Resolución de 12 bits: pasos de un dieciseisavo de grado.
const DOCE_BITS: u8 = 0b0110_0000;
const DORMIDO: u8 = 0b0000_0001;

/// Temperatura en milésimas de grado Celsius.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Temperatura(pub i32);

impl core::fmt::Display for Temperatura {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let signo = if self.0 < 0 { "-" } else { "" };
        let decimas = (self.0.abs() + 50) / 100;
        write!(f, "{signo}{},{} °C", decimas / 10, decimas % 10)
    }
}

/// Convierte los dos bytes del registro en una temperatura.
pub fn convertir(bytes: [u8; 2]) -> Temperatura {
    // 12 bits con signo, pegados a la izquierda. Cada unidad son 62,5 milésimas.
    let pasos = i32::from(i16::from_be_bytes(bytes) >> 4);
    Temperatura(pasos * 625 / 10)
}

/// Un termómetro conectado a un bus I2C.
pub struct Termometro<B> {
    bus: B,
    direccion: u8,
}

impl<B: I2c> Termometro<B> {
    /// Prepara el termómetro en la resolución más fina.
    pub fn nuevo(bus: B, direccion: u8) -> Result<Self, B::Error> {
        let mut t = Self { bus, direccion };
        t.bus.write(direccion, &[CONFIGURACION, DOCE_BITS])?;
        Ok(t)
    }

    pub fn medir(&mut self) -> Result<Temperatura, B::Error> {
        let mut bytes = [0; 2];
        self.bus
            .write_read(self.direccion, &[TEMPERATURA], &mut bytes)?;
        Ok(convertir(bytes))
    }

    /// Lo deja en reposo, gastando muy poco, y devuelve el bus.
    pub fn dormir(mut self) -> Result<B, B::Error> {
        self.bus
            .write(self.direccion, &[CONFIGURACION, DOCE_BITS | DORMIDO])?;
        Ok(self.bus)
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use embedded_hal::i2c::{ErrorKind, ErrorType, NoAcknowledgeSource, Operation};

    /// Un bus de mentira con un solo termómetro en la dirección 0x48.
    struct Falso {
        registros: [[u8; 2]; 4],
        puntero: usize,
    }

    impl ErrorType for Falso {
        type Error = ErrorKind;
    }

    impl I2c for Falso {
        fn transaction(
            &mut self,
            direccion: u8,
            pasos: &mut [Operation<'_>],
        ) -> Result<(), ErrorKind> {
            if direccion != 0x48 {
                return Err(ErrorKind::NoAcknowledge(NoAcknowledgeSource::Address));
            }
            for paso in pasos {
                match paso {
                    Operation::Write([registro, datos @ ..]) => {
                        self.puntero = usize::from(*registro);
                        self.registros[self.puntero][..datos.len()].copy_from_slice(datos);
                    }
                    Operation::Write([]) => {}
                    Operation::Read(datos) => {
                        let largo = datos.len();
                        datos.copy_from_slice(&self.registros[self.puntero][..largo]);
                    }
                }
            }
            Ok(())
        }
    }

    fn bus(temperatura: [u8; 2]) -> Falso {
        Falso {
            registros: [temperatura, [0; 2], [0; 2], [0; 2]],
            puntero: 0,
        }
    }

    #[test]
    fn valores_de_la_hoja_de_datos() {
        for (bytes, milesimas) in [
            ([0x7F, 0xF0], 127_937),
            ([0x19, 0x00], 25_000),
            ([0x00, 0x40], 250),
            ([0x00, 0x00], 0),
            ([0xFF, 0xC0], -250),
            ([0xE7, 0x00], -25_000),
        ] {
            assert_eq!(convertir(bytes), Temperatura(milesimas), "{bytes:02X?}");
        }
    }

    #[test]
    fn mide_y_se_duerme() -> Result<(), ErrorKind> {
        let mut t = Termometro::nuevo(bus([0x15, 0x80]), 0x48)?;
        assert_eq!(t.medir()?, Temperatura(21_500));
        assert_eq!(t.dormir()?.registros[1][0], 0b0110_0001);
        Ok(())
    }

    #[test]
    fn avisa_si_no_hay_nadie() {
        assert!(Termometro::nuevo(bus([0, 0]), 0x49).is_err());
    }

    #[test]
    fn se_muestra_en_decimas() {
        let texto = [21_500, -250, 99_960, 0].map(|m| Temperatura(m).to_string());
        assert_eq!(texto, ["21,5 °C", "-0,3 °C", "100,0 °C", "0,0 °C"]);
    }
}
