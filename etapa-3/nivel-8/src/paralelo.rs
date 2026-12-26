use crate::Indice;
use std::fs;
use std::io;
use std::num::NonZeroUsize;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::thread;

/// Lo que ha pasado al leer una lista de archivos.
#[derive(Debug, Default)]
pub struct Informe {
    /// Las palabras encontradas.
    pub indice: Indice,
    /// Los archivos que no se han podido leer, en orden, con su motivo.
    pub fallos: Vec<(usize, io::Error)>,
    /// Cuántos archivos se han intentado, hayan salido bien o mal.
    pub vistos: usize,
}

impl Informe {
    fn leer(&mut self, numero: usize, ruta: &PathBuf) {
        self.vistos += 1;
        match fs::read_to_string(ruta) {
            Ok(texto) => self.indice.anadir(numero, &texto),
            Err(e) => self.fallos.push((numero, e)),
        }
    }

    fn unir(&mut self, otro: Self) {
        self.indice.unir(otro.indice);
        self.fallos.extend(otro.fallos);
        self.vistos += otro.vistos;
    }
}

/// La versión tonta: un archivo detrás de otro. Sirve para comparar.
pub fn indexar_en_orden(archivos: &[PathBuf]) -> Informe {
    let mut informe = Informe::default();
    for (numero, ruta) in archivos.iter().enumerate() {
        informe.leer(numero, ruta);
    }
    informe
}

/// Reparte los archivos entre `hilos` trabajadores.
///
/// Si `parar` pasa a ser `true`, cada trabajador termina el archivo que tiene
/// entre manos y no empieza otro. El informe contiene todo lo leído hasta ahí.
///
/// # Panics
///
/// Si un trabajador entra en pánico, el pánico continúa en quien llama.
pub fn indexar(archivos: &[PathBuf], hilos: NonZeroUsize, parar: &AtomicBool) -> Informe {
    let siguiente = AtomicUsize::new(0);
    let trabajar = || {
        let mut mio = Informe::default();
        while !parar.load(Ordering::Relaxed) {
            let numero = siguiente.fetch_add(1, Ordering::Relaxed);
            let Some(ruta) = archivos.get(numero) else {
                break;
            };
            mio.leer(numero, ruta);
        }
        mio
    };

    let mut total = Informe::default();
    thread::scope(|s| {
        let equipo: Vec<_> = (0..hilos.get()).map(|_| s.spawn(trabajar)).collect();
        for trabajador in equipo {
            match trabajador.join() {
                Ok(parte) => total.unir(parte),
                Err(panico) => std::panic::resume_unwind(panico),
            }
        }
    });
    total.fallos.sort_by_key(|(numero, _)| *numero);
    total
}
