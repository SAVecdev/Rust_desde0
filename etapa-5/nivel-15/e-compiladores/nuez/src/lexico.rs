//! Del texto a las piezas.
use crate::error::{Error, Zona};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pieza<'t> {
    Numero(i64),
    Nombre(&'t str),
    /// Una palabra del lenguaje: `sea`, `si`, `mientras`…
    Palabra(&'t str),
    /// `+`, `<=`, `(`…
    Signo(&'t str),
    Fin,
}

const PALABRAS: [&str; 12] = [
    "fun", "sea", "si", "sino", "mientras", "escribe", "devuelve", "cierto", "falso", "Entero",
    "Logico", "Nada",
];

/// Los de dos letras, delante: si no, `<=` se leería como `<` y `=`.
const SIGNOS: [&str; 23] = [
    "->", "==", "!=", "<=", ">=", "&&", "||", "+", "-", "*", "/", "%", "<", ">", "=", "!", "(",
    ")", "{", "}", ",", ";", ":",
];

pub fn piezas(texto: &str) -> Result<Vec<(Pieza<'_>, Zona)>, Vec<Error>> {
    let mut salida = Vec::new();
    let mut errores = Vec::new();
    let mut i = 0;
    while let Some(letra) = texto[i..].chars().next() {
        let resto = &texto[i..];
        let mientras = |vale: fn(char) -> bool| resto.find(|c| !vale(c)).unwrap_or(resto.len());
        let (pieza, largo) = if letra.is_whitespace() {
            i += letra.len_utf8();
            continue;
        } else if resto.starts_with('#') {
            i += resto.find('\n').unwrap_or(resto.len());
            continue;
        } else if letra.is_ascii_digit() {
            let largo = mientras(|c| c.is_ascii_digit() || c == '_');
            match resto[..largo].replace('_', "").parse() {
                Ok(n) => (Pieza::Numero(n), largo),
                Err(_) => {
                    errores.push(Error::new("este número no cabe en 64 bits", i..i + largo));
                    i += largo;
                    continue;
                }
            }
        } else if letra.is_alphabetic() || letra == '_' {
            let largo = mientras(|c| c.is_alphanumeric() || c == '_');
            let nombre = &resto[..largo];
            if PALABRAS.contains(&nombre) {
                (Pieza::Palabra(nombre), largo)
            } else {
                (Pieza::Nombre(nombre), largo)
            }
        } else if let Some(signo) = SIGNOS.iter().find(|s| resto.starts_with(**s)) {
            (Pieza::Signo(signo), signo.len())
        } else {
            let largo = letra.len_utf8();
            errores.push(Error::new(format!("no sé qué es «{letra}»"), i..i + largo));
            i += largo;
            continue;
        };
        salida.push((pieza, i..i + largo));
        i += largo;
    }
    salida.push((Pieza::Fin, texto.len()..texto.len()));
    if errores.is_empty() {
        Ok(salida)
    } else {
        Err(errores)
    }
}
