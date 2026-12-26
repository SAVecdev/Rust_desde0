use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::mpsc::{Receiver, SyncSender, TrySendError, sync_channel};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};

type Tarea = Box<dyn FnOnce() + Send>;

pub struct Grupo {
    entrada: Option<SyncSender<Tarea>>,
    equipo: Vec<JoinHandle<usize>>,
}

/// El grupo está lleno o cerrado.
#[derive(Debug, PartialEq)]
pub struct Rechazada;

impl Grupo {
    pub fn nuevo(trabajadores: usize, cola: usize) -> Self {
        assert!(trabajadores > 0, "hace falta al menos un trabajador");
        let (entrada, salida) = sync_channel::<Tarea>(cola);
        let salida = Arc::new(Mutex::new(salida));
        let equipo = (0..trabajadores)
            .map(|_| {
                let salida = Arc::clone(&salida);
                thread::spawn(move || trabajar(&salida))
            })
            .collect();
        Self {
            entrada: Some(entrada),
            equipo,
        }
    }

    /// Espera sitio en la cola si hace falta.
    pub fn ejecutar(&self, tarea: impl FnOnce() + Send + 'static) -> Result<(), Rechazada> {
        let entrada = self.entrada.as_ref().ok_or(Rechazada)?;
        entrada.send(Box::new(tarea)).map_err(|_| Rechazada)
    }

    /// No espera: si la cola está llena, dice que no.
    pub fn intentar(&self, tarea: impl FnOnce() + Send + 'static) -> Result<(), Rechazada> {
        let entrada = self.entrada.as_ref().ok_or(Rechazada)?;
        entrada.try_send(Box::new(tarea)).map_err(|e| match e {
            TrySendError::Full(_) | TrySendError::Disconnected(_) => Rechazada,
        })
    }

    /// No acepta más, termina lo pendiente y devuelve cuántas tareas fallaron.
    pub fn cerrar(mut self) -> usize {
        self.terminar()
    }

    fn terminar(&mut self) -> usize {
        drop(self.entrada.take());
        self.equipo.drain(..).map(|h| h.join().unwrap_or(0)).sum()
    }
}

impl Drop for Grupo {
    fn drop(&mut self) {
        self.terminar();
    }
}

fn trabajar(salida: &Mutex<Receiver<Tarea>>) -> usize {
    let mut fallos = 0;
    loop {
        let siguiente = salida.lock().unwrap().recv();
        let Ok(tarea) = siguiente else {
            return fallos;
        };
        if catch_unwind(AssertUnwindSafe(tarea)).is_err() {
            fallos += 1;
        }
    }
}

fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let suma = Arc::new(Mutex::new(0));
    let grupo = Grupo::nuevo(3, 4);
    for n in 1..=10 {
        let suma = Arc::clone(&suma);
        grupo
            .ejecutar(move || {
                assert!(n != 7, "el 7 trae mala suerte");
                *suma.lock().unwrap() += n;
            })
            .unwrap();
    }
    let fallos = grupo.cerrar();
    println!("Suma {} con {fallos} fallo", suma.lock().unwrap());
}
