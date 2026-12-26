//! Una casilla del mapa de memoria que en realidad es un mando.

use core::ptr;

/// Un registro de 32 bits de un periférico.
#[derive(Clone, Copy)]
pub struct Registro(usize);

impl Registro {
    /// # Safety
    /// `direccion` debe ser la de un registro de 32 bits que exista en este
    /// microcontrolador, y leerlo o escribirlo no debe romper la memoria de Rust.
    pub const unsafe fn en(direccion: usize) -> Self {
        Self(direccion)
    }

    pub fn leer(self) -> u32 {
        // SAFETY: quien creó el registro prometió que la dirección es válida.
        unsafe { ptr::read_volatile(self.0 as *const u32) }
    }

    pub fn escribir(self, valor: u32) {
        // SAFETY: igual que en `leer`.
        unsafe { ptr::write_volatile(self.0 as *mut u32, valor) }
    }

    /// Enciende los bits indicados sin tocar los demás.
    pub fn encender(self, bits: u32) {
        self.escribir(self.leer() | bits);
    }

    pub fn apagar(self, bits: u32) {
        self.escribir(self.leer() & !bits);
    }
}
