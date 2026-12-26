//! Catálogo de una biblioteca con búsqueda por palabras.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::error::Error;
use std::fmt;
use std::num::ParseIntError;
use std::str::FromStr;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Libro {
    pub titulo: String,
    pub autor: String,
    pub ano: u16,
    pub temas: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErrorLibro {
    Campos(usize),
    Vacio(&'static str),
    Ano(ParseIntError),
}

impl fmt::Display for ErrorLibro {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::Campos(n) => write!(f, "hay {n} campos y hacen falta 4"),
            Self::Vacio(campo) => write!(f, "falta {campo}"),
            Self::Ano(_) => write!(f, "el año no es un número"),
        }
    }
}

impl Error for ErrorLibro {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Ano(causa) => Some(causa),
            Self::Campos(_) | Self::Vacio(_) => None,
        }
    }
}

impl From<ParseIntError> for ErrorLibro {
    fn from(causa: ParseIntError) -> Self {
        Self::Ano(causa)
    }
}

impl FromStr for Libro {
    type Err = ErrorLibro;

    /// Lee `título; autor; año; tema, tema`.
    fn from_str(linea: &str) -> Result<Self, ErrorLibro> {
        let campos: Vec<&str> = linea.split(';').map(str::trim).collect();
        let [titulo, autor, ano, temas] = campos.as_slice() else {
            return Err(ErrorLibro::Campos(campos.len()));
        };
        if titulo.is_empty() {
            return Err(ErrorLibro::Vacio("el título"));
        }
        if autor.is_empty() {
            return Err(ErrorLibro::Vacio("el autor"));
        }
        Ok(Self {
            titulo: titulo.to_string(),
            autor: autor.to_string(),
            ano: ano.parse()?,
            temas: temas
                .split(',')
                .map(|t| t.trim().to_lowercase())
                .filter(|t| !t.is_empty())
                .collect(),
        })
    }
}

impl fmt::Display for Libro {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}, de {} ({})", self.titulo, self.autor, self.ano)
    }
}

/// Palabras de un texto preparadas para comparar: minúsculas y sin tildes.
pub fn claves(texto: &str) -> impl Iterator<Item = String> {
    texto
        .split(|c: char| !c.is_alphanumeric())
        .filter(|p| !p.is_empty())
        .map(|p| p.to_lowercase().chars().map(sin_tilde).collect())
}

fn sin_tilde(c: char) -> char {
    match c {
        'á' => 'a',
        'é' => 'e',
        'í' => 'i',
        'ó' => 'o',
        'ú' | 'ü' => 'u',
        otro => otro,
    }
}

/// Los libros y un índice que dice en cuáles aparece cada palabra.
#[derive(Debug, Default)]
pub struct Catalogo {
    libros: Vec<Libro>,
    indice: HashMap<String, BTreeSet<usize>>,
}

impl Catalogo {
    pub fn nuevo() -> Self {
        Self::default()
    }

    pub fn anadir(&mut self, libro: Libro) {
        let posicion = self.libros.len();
        for texto in [&libro.titulo, &libro.autor] {
            for clave in claves(texto) {
                self.indice.entry(clave).or_default().insert(posicion);
            }
        }
        self.libros.push(libro);
    }

    pub fn libros(&self) -> impl Iterator<Item = &Libro> {
        self.libros.iter()
    }

    /// Libros que contienen todas las palabras de la consulta.
    pub fn buscar(&self, consulta: &str) -> Vec<&Libro> {
        let mut conjuntos = Vec::new();
        for clave in claves(consulta) {
            match self.indice.get(&clave) {
                Some(posiciones) => conjuntos.push(posiciones),
                None => return Vec::new(),
            }
        }
        let Some((primero, resto)) = conjuntos.split_first() else {
            return Vec::new();
        };
        primero
            .iter()
            .filter(|p| resto.iter().all(|c| c.contains(p)))
            .map(|p| &self.libros[*p])
            .collect()
    }

    /// Libros que cumplen una condición cualquiera.
    pub fn filtrar(&self, cumple: impl Fn(&Libro) -> bool) -> impl Iterator<Item = &Libro> {
        self.libros.iter().filter(move |l| cumple(l))
    }

    /// Cuántos libros hay de cada tema, en orden alfabético.
    pub fn temas(&self) -> BTreeMap<&str, usize> {
        let mut cuenta = BTreeMap::new();
        for tema in self.libros.iter().flat_map(|l| &l.temas) {
            *cuenta.entry(tema.as_str()).or_default() += 1;
        }
        cuenta
    }
}

impl FromIterator<Libro> for Catalogo {
    fn from_iter<I: IntoIterator<Item = Libro>>(libros: I) -> Self {
        let mut catalogo = Self::nuevo();
        for libro in libros {
            catalogo.anadir(libro);
        }
        catalogo
    }
}
