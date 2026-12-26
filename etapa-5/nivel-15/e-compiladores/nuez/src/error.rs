//! Errores que señalan el sitio exacto.
use std::fmt::Write;
use std::ops::Range;

/// Un trozo del texto, en bytes.
pub type Zona = Range<usize>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error {
    pub mensaje: String,
    pub zona: Zona,
    /// Otro sitio que ayuda a entenderlo.
    pub nota: Option<(String, Zona)>,
}

impl Error {
    pub fn new(mensaje: impl Into<String>, zona: Zona) -> Self {
        Self {
            mensaje: mensaje.into(),
            zona,
            nota: None,
        }
    }

    pub fn con_nota(mut self, nota: impl Into<String>, zona: Zona) -> Self {
        self.nota = Some((nota.into(), zona));
        self
    }

    /// Dibuja el error sobre el texto original.
    pub fn dibujar(&self, texto: &str) -> String {
        let mut s = format!("error: {}\n", self.mensaje);
        subrayar(&mut s, texto, &self.zona, '^', "");
        if let Some((nota, zona)) = &self.nota {
            subrayar(&mut s, texto, zona, '-', nota);
        }
        s
    }
}

fn subrayar(s: &mut String, texto: &str, zona: &Zona, marca: char, nota: &str) {
    let inicio = zona.start.min(texto.len());
    let principio = texto[..inicio].rfind('\n').map_or(0, |i| i + 1);
    let numero = texto[..inicio].matches('\n').count() + 1;
    let linea = texto[principio..].lines().next().unwrap_or("");
    // Se cuenta en letras y no en bytes: una «ñ» ocupa dos bytes y un hueco.
    let antes = texto[principio..inicio].chars().count();
    let fin = zona
        .end
        .clamp(inicio, principio + linea.len().max(inicio - principio));
    let largo = texto[inicio..fin].chars().count().max(1);
    let marcas = marca.to_string().repeat(largo);
    let _ = writeln!(s, "{numero:>4} | {linea}");
    let _ = writeln!(s, "     | {:antes$}{marcas} {nota}", "");
    while s.ends_with(" \n") {
        s.truncate(s.len() - 2);
        s.push('\n');
    }
}
