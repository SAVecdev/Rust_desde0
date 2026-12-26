//! El puerto serie: letras de una en una por un cable.

use crate::registro::Registro;
use core::fmt;

const UART0: usize = 0x4000_C000;
// SAFETY: direcciones de la hoja de datos del LM3S6965, capítulo 13.
const DATOS: Registro = unsafe { Registro::en(UART0) };
const ESTADO: Registro = unsafe { Registro::en(UART0 + 0x18) };
const CONTROL: Registro = unsafe { Registro::en(UART0 + 0x30) };
const AVISOS: Registro = unsafe { Registro::en(UART0 + 0x38) };
const LIMPIAR: Registro = unsafe { Registro::en(UART0 + 0x44) };

const VACIO: u32 = 1 << 4;
const LLENO: u32 = 1 << 5;
const AVISO_LLEGADA: u32 = 1 << 4;

/// Escribe por el puerto serie. Implementa `fmt::Write`, así que admite `writeln!`.
pub struct Serie;

impl fmt::Write for Serie {
    fn write_str(&mut self, texto: &str) -> fmt::Result {
        for b in texto.bytes() {
            while ESTADO.leer() & LLENO != 0 {}
            DATOS.escribir(u32::from(b));
        }
        Ok(())
    }
}

/// Como `println!`, pero por el puerto serie.
#[macro_export]
macro_rules! linea {
    ($($trozo:tt)*) => {{
        use core::fmt::Write;
        // Escribir en el puerto serie no puede fallar.
        let _ = writeln!($crate::serie::Serie, $($trozo)*);
    }};
}

/// La siguiente letra recibida, si hay alguna esperando.
pub fn leer() -> Option<u8> {
    (ESTADO.leer() & VACIO == 0).then(|| DATOS.leer() as u8)
}

/// Pide una interrupción cada vez que llegue una letra.
pub fn avisar_al_llegar() {
    CONTROL.encender(0x301); // en marcha, enviando y recibiendo
    AVISOS.encender(AVISO_LLEGADA);
}

/// Da por atendida la interrupción.
pub fn atendida() {
    LIMPIAR.escribir(AVISO_LLEGADA);
}
