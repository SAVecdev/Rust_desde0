fn distancia(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut fila: Vec<usize> = (0..=b.len()).collect();
    for (i, x) in a.chars().enumerate() {
        let mut diagonal = fila[0];
        fila[0] = i + 1;
        for (j, y) in b.iter().enumerate() {
            let cambiar = diagonal + usize::from(x != *y);
            diagonal = fila[j + 1];
            fila[j + 1] = cambiar.min(diagonal + 1).min(fila[j] + 1);
        }
    }
    fila[b.len()]
}

fn main() {
    println!("{}", distancia("resumen", "resúmenes"));
    let ordenes = ["anadir", "lista", "resumen", "borrar"];
    let escrito = "resmuen";
    let cerca = ordenes.iter().min_by_key(|o| distancia(o, escrito));
    println!("¿Querías decir {cerca:?}?");
}
