use std::collections::VecDeque;
use std::sync::{Condvar, Mutex};
use std::thread;

pub struct Cola<T> {
    estado: Mutex<Estado<T>>,
    hay_algo: Condvar,
    hay_sitio: Condvar,
    limite: usize,
}

struct Estado<T> {
    cosas: VecDeque<T>,
    cerrada: bool,
}

impl<T> Cola<T> {
    pub fn nueva(limite: usize) -> Self {
        assert!(limite > 0, "una cola sin sitio no sirve");
        Self {
            estado: Mutex::new(Estado {
                cosas: VecDeque::new(),
                cerrada: false,
            }),
            hay_algo: Condvar::new(),
            hay_sitio: Condvar::new(),
            limite,
        }
    }

    /// Espera a que haya sitio. Si la cola está cerrada, devuelve la cosa.
    pub fn poner(&self, cosa: T) -> Result<(), T> {
        let mut e = self
            .hay_sitio
            .wait_while(self.estado.lock().unwrap(), |e| {
                !e.cerrada && e.cosas.len() == self.limite
            })
            .unwrap();
        if e.cerrada {
            return Err(cosa);
        }
        e.cosas.push_back(cosa);
        drop(e);
        self.hay_algo.notify_one();
        Ok(())
    }

    /// Espera a que haya algo. `None` si está cerrada y ya no queda nada.
    pub fn sacar(&self) -> Option<T> {
        let mut e = self
            .hay_algo
            .wait_while(self.estado.lock().unwrap(), |e| {
                !e.cerrada && e.cosas.is_empty()
            })
            .unwrap();
        let cosa = e.cosas.pop_front();
        drop(e);
        if cosa.is_some() {
            self.hay_sitio.notify_one();
        }
        cosa
    }

    pub fn cerrar(&self) {
        self.estado.lock().unwrap().cerrada = true;
        self.hay_algo.notify_all();
        self.hay_sitio.notify_all();
    }
}

fn main() {
    let cola = Cola::nueva(3);
    let total: u32 = thread::scope(|s| {
        let equipo: Vec<_> = (0..4)
            .map(|_| s.spawn(|| std::iter::from_fn(|| cola.sacar()).sum::<u32>()))
            .collect();
        for n in 1..=1000 {
            cola.poner(n).unwrap();
        }
        cola.cerrar();
        equipo.into_iter().map(|h| h.join().unwrap()).sum()
    });
    println!("{total}");
    println!("Poner en una cola cerrada: {:?}", cola.poner(7));
}
