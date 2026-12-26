use clap::Parser;
use std::collections::HashMap;
use std::io::{self, Read};
use std::num::NonZeroUsize;

/// Cuenta las palabras y devuelve las `maximo` más repetidas.
///
/// No distingue mayúsculas. A igualdad de veces, van en orden alfabético.
///
/// ```
/// let r = contador::frecuentes("Sol y sol", 1);
/// assert_eq!(r, [("sol".to_string(), 2)]);
/// ```
pub fn frecuentes(texto: &str, maximo: usize) -> Vec<(String, usize)> {
    let mut veces: HashMap<String, usize> = HashMap::new();
    for palabra in texto
        .split(|c: char| !c.is_alphanumeric())
        .filter(|p| !p.is_empty())
    {
        *veces.entry(palabra.to_lowercase()).or_default() += 1;
    }
    let mut lista: Vec<_> = veces.into_iter().collect();
    lista.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    lista.truncate(maximo);
    lista
}

/// Muestra las palabras más repetidas de un texto.
#[derive(Parser)]
struct Opciones {
    /// Cuántas mostrar
    #[arg(long, default_value = "10")]
    maximo: NonZeroUsize,
}

fn main() -> io::Result<()> {
    let opciones = Opciones::parse();
    let mut texto = String::new();
    io::stdin().read_to_string(&mut texto)?;
    for (palabra, veces) in frecuentes(&texto, opciones.maximo.get()) {
        println!("{veces}  {palabra}");
    }
    Ok(())
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use proptest::prelude::*;

    #[test]
    fn ordena_y_desempata() {
        let r = frecuentes("Pez, gato. ¡GATO! ave", 2);
        assert_eq!(r, [("gato".to_string(), 2), ("ave".to_string(), 1)]);
        assert!(frecuentes("¿? ...", 5).is_empty());
    }

    proptest! {
        #[test]
        fn no_se_pierde_ninguna(palabras in prop::collection::vec("[a-c]{1,2}", 0..30)) {
            let r = frecuentes(&palabras.join(" "), usize::MAX);
            let total: usize = r.iter().map(|(_, n)| n).sum();
            prop_assert_eq!(total, palabras.len());
            prop_assert!(r.is_sorted_by(|a, b| a.1 >= b.1));
        }
    }
}
