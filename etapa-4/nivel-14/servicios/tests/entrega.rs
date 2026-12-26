//! Los avisos llegan todos, una vez cada uno, aunque la red haga de las suyas.

use adaptadores::AlmacenMemoria;
use aplicacion::{Almacen, Avisador, Biblioteca, FalloEnvio, Mensaje};
use dominio::{Dia, Isbn, SocioId};
use servicios::Avisos;
use std::path::PathBuf;

/// Una red que falla según un guion: antes de entregar, o después.
struct RedMala<'a> {
    avisos: &'a mut Avisos,
    guion: std::vec::IntoIter<Pasa>,
}

#[derive(Clone, Copy)]
enum Pasa {
    Bien,
    SePierde,
    /// Llega, pero la respuesta se pierde. Quien envía no puede saberlo.
    SePierdeLaRespuesta,
}

impl Avisador for RedMala<'_> {
    fn enviar(&mut self, mensaje: &Mensaje) -> Result<(), FalloEnvio> {
        match self.guion.next().unwrap_or(Pasa::Bien) {
            Pasa::Bien => self.avisos.enviar(mensaje),
            Pasa::SePierde => Err(FalloEnvio("sin conexión".into())),
            Pasa::SePierdeLaRespuesta => {
                self.avisos.enviar(mensaje)?;
                Err(FalloEnvio("sin respuesta".into()))
            }
        }
    }
}

struct Archivo(PathBuf);

impl Drop for Archivo {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

fn archivo(nombre: &str) -> Archivo {
    Archivo(std::env::temp_dir().join(format!("avisos-{}-{nombre}", std::process::id())))
}

#[test]
fn cada_aviso_llega_una_vez() {
    use Pasa::*;
    let ana = SocioId(1);
    let libros: [Isbn; 3] =
        ["9780306406157", "9788437604947", "9780131103627"].map(|i| i.parse().unwrap());
    // Todos los guiones de cuatro pasos: 81 redes distintas.
    let opciones = [Bien, SePierde, SePierdeLaRespuesta];
    for n in 0..81_usize {
        let guion: Vec<Pasa> = (0..4).map(|i| opciones[n / 3_usize.pow(i) % 3]).collect();
        let ruta = archivo(&format!("guion-{n}"));
        let mut b = Biblioteca::nueva(AlmacenMemoria::default());
        b.alta(ana).unwrap();
        for isbn in libros {
            b.prestar(ana, isbn, Dia(0)).unwrap();
        }
        let mut avisos = Avisos::abrir(&ruta.0).unwrap();
        let mut red = RedMala {
            avisos: &mut avisos,
            guion: guion.into_iter(),
        };
        let mut intentos = 0;
        while b.repartir(&mut red).is_err() {
            intentos += 1;
            assert!(intentos <= 4, "con cuatro fallos como mucho debe acabar");
        }
        assert!(b.almacen().pendientes(10).unwrap().is_empty());
        let textos: Vec<&str> = avisos.de(1).collect();
        assert_eq!(textos.len(), 3, "guion {n}");
        for (texto, isbn) in textos.iter().zip(libros) {
            assert!(texto.contains(&isbn.to_string()), "por orden");
        }
    }
}

#[test]
fn recuerda_lo_atendido_al_reiniciar() {
    let ruta = archivo("reinicio");
    let mensaje = |id| {
        serde_json::from_value(serde_json::json!({
            "id": id, "tipo": "prestado", "socio": 1, "isbn": "9780306406157", "vence": 9
        }))
        .unwrap()
    };
    let mut avisos = Avisos::abrir(&ruta.0).unwrap();
    avisos.recibir(mensaje(1)).unwrap();
    drop(avisos);
    let mut avisos = Avisos::abrir(&ruta.0).unwrap();
    avisos.recibir(mensaje(1)).unwrap();
    assert_eq!(avisos.de(1).count(), 1);
    assert!(avisos.recibir(mensaje(3)).is_err(), "falta el 2");
}
