/// Separa un texto en palabras. Cada una es una vista del original.
pub fn palabras(texto: &str) -> Vec<&str> {
    texto
        .split(|c: char| !c.is_alphanumeric())
        .filter(|parte| !parte.is_empty())
        .collect()
}

/// Cuenta cuántas veces aparece una palabra, sin distinguir mayúsculas.
pub fn contar(texto: &str, buscada: &str) -> usize {
    let buscada = buscada.to_lowercase();
    let mut total = 0;
    for palabra in palabras(texto) {
        if palabra.to_lowercase() == buscada {
            total += 1;
        }
    }
    total
}

/// La palabra con más caracteres. Si hay empate, la primera.
pub fn mas_larga(texto: &str) -> Option<&str> {
    let lista = palabras(texto);
    let mut mejor = *lista.first()?;
    for palabra in lista {
        if palabra.chars().count() > mejor.chars().count() {
            mejor = palabra;
        }
    }
    Some(mejor)
}

/// Líneas que contienen la palabra, con su número empezando en uno.
pub fn lineas_con<'a>(texto: &'a str, buscada: &str) -> Vec<(usize, &'a str)> {
    let mut encontradas = Vec::new();
    for (i, linea) in texto.lines().enumerate() {
        if contar(linea, buscada) > 0 {
            encontradas.push((i + 1, linea));
        }
    }
    encontradas
}
