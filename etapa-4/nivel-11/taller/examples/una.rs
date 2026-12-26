use std::cell::UnsafeCell;
use std::mem::MaybeUninit;
use std::sync::atomic::{
    AtomicU8,
    Ordering::{Acquire, Relaxed, Release},
};

const VACIA: u8 = 0;
const ESCRIBIENDO: u8 = 1;
const LISTA: u8 = 2;

pub struct Una<T> {
    estado: AtomicU8,
    valor: UnsafeCell<MaybeUninit<T>>,
}

// SAFETY: solo escribe el hilo que logra pasar de VACIA a ESCRIBIENDO, y se
// lee después de ver LISTA. `Send` porque el valor puede crearse en un hilo y
// soltarse en otro. `Sync` porque varios pueden tener `&T` a la vez.
unsafe impl<T: Send + Sync> Sync for Una<T> {}

impl<T> Una<T> {
    pub const fn nueva() -> Self {
        Self {
            estado: AtomicU8::new(VACIA),
            valor: UnsafeCell::new(MaybeUninit::uninit()),
        }
    }

    pub fn poner(&self, valor: T) -> Result<(), T> {
        if self
            .estado
            .compare_exchange(VACIA, ESCRIBIENDO, Relaxed, Relaxed)
            .is_err()
        {
            return Err(valor);
        }
        // SAFETY: somos los únicos que han pasado a ESCRIBIENDO, y nadie lee
        // hasta ver LISTA.
        unsafe { (*self.valor.get()).write(valor) };
        self.estado.store(LISTA, Release);
        Ok(())
    }

    pub fn ver(&self) -> Option<&T> {
        // SAFETY: LISTA se publica después de escribir, y a partir de ahí
        // nadie vuelve a modificar el valor.
        (self.estado.load(Acquire) == LISTA)
            .then(|| unsafe { (*self.valor.get()).assume_init_ref() })
    }
}

impl<T> Drop for Una<T> {
    fn drop(&mut self) {
        if *self.estado.get_mut() == LISTA {
            // SAFETY: hay un valor, y `&mut self` garantiza que nadie lo usa.
            unsafe { self.valor.get_mut().assume_init_drop() };
        }
    }
}

fn main() {
    static CONFIG: Una<String> = Una::nueva();
    let ganadores: usize = std::thread::scope(|s| {
        let hilos: Vec<_> = (0..4)
            .map(|n| s.spawn(move || CONFIG.poner(format!("hilo {n}")).is_ok()))
            .collect();
        hilos.into_iter().map(|h| h.join().unwrap() as usize).sum()
    });
    println!(
        "{ganadores} escritor, ¿hay valor? {}",
        CONFIG.ver().is_some()
    );
    println!("{}", CONFIG.poner("tarde".into()).unwrap_err());
}
