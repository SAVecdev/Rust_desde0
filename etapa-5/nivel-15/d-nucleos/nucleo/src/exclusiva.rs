//! Una variable global que solo se toca con las interrupciones apagadas.
use crate::maquina;
use core::cell::RefCell;

pub struct Exclusiva<T>(RefCell<T>);

// SAFETY: hay un solo procesador y `con` apaga las interrupciones: nadie más
// puede entrar mientras dura el préstamo. Con dos núcleos haría falta un cerrojo.
unsafe impl<T: Send> Sync for Exclusiva<T> {}

impl<T> Exclusiva<T> {
    pub const fn new(valor: T) -> Self {
        Self(RefCell::new(valor))
    }

    pub fn con<R>(&self, trabajo: impl FnOnce(&mut T) -> R) -> R {
        let estaban = maquina::sin_interrupciones();
        let resultado = trabajo(&mut self.0.borrow_mut());
        if estaban {
            maquina::con_interrupciones();
        }
        resultado
    }
}
