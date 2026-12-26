fn main() {
    let datos = [0, 4, 6, 9];
    let mut i = 0;
    let encontrado = loop {
        if i == datos.len() {
            break None;
        }
        let valor = datos[i];
        i += 1;
        if valor <= 5 {
            continue;
        }
        if valor % 3 == 0 {
            break Some(valor);
        }
    };
    println!("Resultado {encontrado:?}, leídos {i}");
    while i > 0 {
        i -= 1;
        println!("Regreso {}", datos[i]);
    }
}
