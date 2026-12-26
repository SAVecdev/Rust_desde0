use super::bytes::Parcial;
use crate::Resumen;
use std::num::NonZeroUsize;
use std::thread;

/// Versión 4. La 3, repartida entre varios hilos.
pub fn paralela(texto: &str, hilos: NonZeroUsize) -> Resumen {
    let trozos = repartir(texto, hilos.get());
    let mut total = Parcial::default();
    thread::scope(|s| {
        let tareas: Vec<_> = trozos
            .into_iter()
            .map(|trozo| s.spawn(move || Parcial::de(trozo)))
            .collect();
        for tarea in tareas {
            total.unir(tarea.join().expect("analizar no entra en pánico"));
        }
    });
    total.terminar()
}

/// Corta en `partes` trozos como mucho, siempre después de un salto de línea.
fn repartir(mut texto: &str, partes: usize) -> Vec<&str> {
    let tamano = texto.len().div_ceil(partes).max(1);
    let mut trozos = Vec::with_capacity(partes);
    while !texto.is_empty() {
        let desde = tamano.min(texto.len());
        let fin = memchr::memchr(b'\n', &texto.as_bytes()[desde..])
            .map_or(texto.len(), |i| desde + i + 1);
        let (trozo, resto) = texto.split_at(fin);
        trozos.push(trozo);
        texto = resto;
    }
    trozos
}

#[cfg(test)]
mod pruebas {
    use super::repartir;

    #[test]
    fn no_parte_lineas_ni_pierde_nada() {
        let texto = "uno\ndos\n\ntres y pico\ncuatro";
        for partes in 1..40 {
            let trozos = repartir(texto, partes);
            assert_eq!(trozos.concat(), texto);
            assert!(trozos.len() <= partes);
            for trozo in &trozos[..trozos.len() - 1] {
                assert!(trozo.ends_with('\n'));
            }
        }
        assert!(repartir("", 4).is_empty());
    }
}
