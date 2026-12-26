use catalogo::{Catalogo, Libro};
use std::error::Error;
use std::io;

const FONDO: &str = "\
El faro del norte; Ana Ruiz; 1998; novela, mar
Cartas al faro; Luis Gil; 2015; poesía, mar
Cocina fácil; Ana Peña; 2020; cocina
Historia del puerto; Eva Ríos; 1987; historia, mar
La última página; Ana Ruiz; 2021; novela";

fn cargar(texto: &str) -> Result<Catalogo, Box<dyn Error>> {
    let libros: Result<Vec<Libro>, _> = texto
        .lines()
        .enumerate()
        .map(|(i, linea)| {
            linea
                .parse::<Libro>()
                .map_err(|e| format!("línea {}: {e}", i + 1))
        })
        .collect();
    Ok(libros?.into_iter().collect())
}

fn mostrar<'a>(libros: impl IntoIterator<Item = &'a Libro>) {
    let mut total = 0;
    for libro in libros {
        println!("  {libro}");
        total += 1;
    }
    println!("  {total} encontrados");
}

fn atender(catalogo: &Catalogo, linea: &str) {
    match linea.trim().split_once(' ').unwrap_or((linea.trim(), "")) {
        ("buscar", consulta) => mostrar(catalogo.buscar(consulta)),
        ("tema", tema) => {
            mostrar(catalogo.filtrar(|l| l.temas.iter().any(|t| t == tema)));
        }
        ("desde", ano) => match ano.parse::<u16>() {
            Ok(ano) => mostrar(catalogo.filtrar(|l| l.ano >= ano)),
            Err(e) => println!("  «{ano}» no es un año: {e}"),
        },
        ("temas", _) => {
            for (tema, n) in catalogo.temas() {
                println!("  {tema}: {n}");
            }
        }
        _ => println!("  Órdenes: buscar, tema, desde, temas, salir"),
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let catalogo = cargar(FONDO)?;
    println!("{} libros. ¿Qué buscas?", catalogo.libros().count());
    for linea in io::stdin().lines() {
        let linea = linea?;
        if linea.trim() == "salir" {
            break;
        }
        atender(&catalogo, &linea);
    }
    Ok(())
}
