fn main() {
    let dato = "  Sol  ";
    println!("Original [{dato}]");
    let dato = dato.trim();
    {
        let dato = dato.len();
        println!("Dentro {dato}");
    }
    let ancho = {
        let margen = 2;
        dato.len() + 2 * margen
    };
    println!("Fuera [{dato}], ancho {ancho}");
}
