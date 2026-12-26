use rayon::prelude::*;
use std::collections::HashMap;

type Conteo = HashMap<String, u32>;

fn unir(mut a: Conteo, b: Conteo) -> Conteo {
    for (palabra, veces) in b {
        *a.entry(palabra).or_default() += veces;
    }
    a
}

fn main() {
    let lineas = ["el gato y el perro", "un gato duerme", "el perro ladra"].repeat(1000);
    let conteo = lineas
        .par_iter()
        .fold(Conteo::new, |mut mio, linea| {
            for palabra in linea.split_whitespace() {
                *mio.entry(palabra.to_string()).or_default() += 1;
            }
            mio
        })
        .reduce(Conteo::new, unir);
    println!(
        "el: {}, gato: {}, ladra: {}",
        conteo["el"], conteo["gato"], conteo["ladra"]
    );
}
