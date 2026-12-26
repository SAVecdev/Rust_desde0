fn sin_tilde(c: char) -> char {
    match c {
        'á' | 'à' | 'ä' | 'â' => 'a',
        'é' | 'è' | 'ë' | 'ê' => 'e',
        'í' | 'ì' | 'ï' | 'î' => 'i',
        'ó' | 'ò' | 'ö' | 'ô' => 'o',
        'ú' | 'ù' | 'ü' | 'û' => 'u',
        otro => otro,
    }
}

fn clave(nombre: &str) -> String {
    nombre
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
        .chars()
        .map(sin_tilde)
        .collect()
}

fn main() {
    let lista = ["José  Peña", "JOSE PEÑA", " jose peña ", "José Pena"];
    for nombre in lista {
        println!("{nombre:?} → {:?}", clave(nombre));
    }
}
