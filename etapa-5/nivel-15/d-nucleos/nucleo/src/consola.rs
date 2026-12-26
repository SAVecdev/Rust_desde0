//! El puerto serie: por aquí salen las letras y entran las teclas.
use crate::exclusiva::Exclusiva;
use core::fmt::{self, Write};

const UART: *mut u8 = 0x1000_0000 as *mut u8;
const DATO: usize = 0;
const AVISOS: usize = 1;
const ESTADO: usize = 5;
const HAY_DATO: u8 = 1;
const PUEDO_ESCRIBIR: u8 = 1 << 5;

pub struct Consola(());

impl Consola {
    fn leer(&self, registro: usize) -> u8 {
        // SAFETY: son los registros del puerto serie de la máquina `virt`.
        unsafe { UART.add(registro).read_volatile() }
    }

    fn escribir(&mut self, registro: usize, valor: u8) {
        // SAFETY: igual que en `leer`, y `&mut` garantiza que nadie más escribe.
        unsafe { UART.add(registro).write_volatile(valor) }
    }

    pub fn byte(&mut self, b: u8) {
        while self.leer(ESTADO) & PUEDO_ESCRIBIR == 0 {}
        self.escribir(DATO, b);
    }

    pub fn tecla(&mut self) -> Option<u8> {
        (self.leer(ESTADO) & HAY_DATO != 0).then(|| self.leer(DATO))
    }

    /// Pide una interrupción por cada tecla.
    pub fn avisar_teclas(&mut self) {
        self.escribir(AVISOS, 1);
    }
}

impl Write for Consola {
    fn write_str(&mut self, texto: &str) -> fmt::Result {
        for b in texto.bytes() {
            self.byte(b);
        }
        Ok(())
    }
}

pub static CONSOLA: Exclusiva<Consola> = Exclusiva::new(Consola(()));

#[macro_export]
macro_rules! escribe {
    ($($a:tt)*) => {{
        use core::fmt::Write;
        // Escribir por el puerto serie no puede fallar.
        let _ = $crate::consola::CONSOLA.con(|c| write!(c, $($a)*));
    }};
}

#[macro_export]
macro_rules! linea {
    () => { $crate::escribe!("\n") };
    ($($a:tt)*) => { $crate::escribe!("{}\n", format_args!($($a)*)) };
}
