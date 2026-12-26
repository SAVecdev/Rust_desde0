fn colocar(n: usize, puestas: &mut Vec<usize>, pruebas: &mut u64) -> bool {
    let fila = puestas.len();
    if fila == n {
        return true;
    }
    for columna in 0..n {
        *pruebas += 1;
        let segura = puestas
            .iter()
            .enumerate()
            .all(|(f, &c)| c != columna && c.abs_diff(columna) != fila - f);
        if segura {
            puestas.push(columna); // pruebo
            if colocar(n, puestas, pruebas) {
                return true;
            }
            puestas.pop(); // me arrepiento
        }
    }
    false
}

fn main() {
    let (mut puestas, mut pruebas) = (Vec::new(), 0);
    if colocar(8, &mut puestas, &mut pruebas) {
        for &c in &puestas {
            println!("{}♛{}", "· ".repeat(c), " ·".repeat(7 - c));
        }
    }
    println!("{pruebas} pruebas");
}
