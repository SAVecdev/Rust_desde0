struct Carpeta {
    nombre: &'static str,
    propios: u64,
    dentro: Vec<Carpeta>,
}

fn carpeta(nombre: &'static str, propios: u64, dentro: Vec<Carpeta>) -> Carpeta {
    Carpeta {
        nombre,
        propios,
        dentro,
    }
}

fn tamano(c: &Carpeta) -> u64 {
    c.propios + c.dentro.iter().map(tamano).sum::<u64>()
}

fn mostrar(c: &Carpeta, nivel: usize) {
    println!("{}{} ({})", "  ".repeat(nivel), c.nombre, tamano(c));
    for hija in &c.dentro {
        mostrar(hija, nivel + 1);
    }
}

fn main() {
    let fotos = carpeta(
        "fotos",
        5,
        vec![
            carpeta("playa", 40, vec![]),
            carpeta("monte", 10, vec![carpeta("otoño", 25, vec![])]),
        ],
    );
    mostrar(&fotos, 0);
}
