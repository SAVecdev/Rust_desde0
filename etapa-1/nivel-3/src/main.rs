use propiedad::{contar, lineas_con, mas_larga, palabras};
use std::io;

fn main() -> io::Result<()> {
    println!("Pega el texto. Una línea vacía termina.");
    let mut texto = String::new();
    loop {
        let mut linea = String::new();
        if io::stdin().read_line(&mut linea)? == 0 || linea.trim_end().is_empty() {
            break;
        }
        texto.push_str(&linea);
    }

    println!("Palabra que buscas:");
    let mut respuesta = String::new();
    io::stdin().read_line(&mut respuesta)?;
    let buscada = respuesta.trim();

    println!("Palabras: {}", palabras(&texto).len());
    match mas_larga(&texto) {
        Some(palabra) => println!("Más larga: {palabra}"),
        None => println!("No hay palabras"),
    }
    println!("«{buscada}» aparece {} veces", contar(&texto, buscada));
    for (numero, linea) in lineas_con(&texto, buscada) {
        println!("  línea {numero}: {linea}");
    }
    Ok(())
}
