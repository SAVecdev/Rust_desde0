use std::cell::UnsafeCell;
use std::ops::{Deref, DerefMut};
use std::sync::atomic::{
    AtomicBool,
    Ordering::{Acquire, Relaxed, Release},
};
use std::thread;

pub struct Cerrojo<T> {
    tomado: AtomicBool,
    dato: UnsafeCell<T>,
}

// SAFETY: `tomar` solo deja pasar a un hilo cada vez, así que el dato viaja
// de uno a otro sin compartirse. Basta con que se pueda enviar.
unsafe impl<T: Send> Sync for Cerrojo<T> {}

pub struct Guardia<'a, T>(&'a Cerrojo<T>);

impl<T> Cerrojo<T> {
    pub const fn nuevo(dato: T) -> Self {
        Self {
            tomado: AtomicBool::new(false),
            dato: UnsafeCell::new(dato),
        }
    }

    pub fn tomar(&self) -> Guardia<'_, T> {
        while self
            .tomado
            .compare_exchange_weak(false, true, Acquire, Relaxed)
            .is_err()
        {
            while self.tomado.load(Relaxed) {
                thread::yield_now();
            }
        }
        Guardia(self)
    }
}

impl<T> Deref for Guardia<'_, T> {
    type Target = T;

    fn deref(&self) -> &T {
        // SAFETY: mientras existe la guardia, este hilo tiene el cerrojo.
        unsafe { &*self.0.dato.get() }
    }
}

impl<T> DerefMut for Guardia<'_, T> {
    fn deref_mut(&mut self) -> &mut T {
        // SAFETY: como en `deref`, y `&mut self` impide otra referencia
        // salida de esta misma guardia.
        unsafe { &mut *self.0.dato.get() }
    }
}

impl<T> Drop for Guardia<'_, T> {
    fn drop(&mut self) {
        self.0.tomado.store(false, Release);
    }
}

fn main() {
    let cuentas = Cerrojo::nuevo(vec![0_u32; 3]);
    thread::scope(|s| {
        for hilo in 0..3 {
            let cuentas = &cuentas;
            s.spawn(move || {
                for _ in 0..1000 {
                    cuentas.tomar()[hilo] += 1;
                    cuentas.tomar()[0] += 1;
                }
            });
        }
    });
    println!("{:?}", *cuentas.tomar());
}
