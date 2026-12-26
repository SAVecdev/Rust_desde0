use std::collections::HashMap;
use std::fmt;
use std::str::FromStr;

/// Un camino directo hacia otra estación.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Tramo {
    pub(crate) destino: usize,
    pub(crate) minutos: u32,
}

/// Estaciones unidas por tramos de ida y vuelta.
#[derive(Debug, Clone, Default)]
pub struct Red {
    nombres: Vec<String>,
    indices: HashMap<String, usize>,
    tramos: Vec<Vec<Tramo>>,
}

/// Una línea del archivo que no se entiende.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ErrorRed {
    /// Número de línea, empezando en 1.
    pub linea: usize,
    /// Qué le pasa.
    pub motivo: Motivo,
}

/// Por qué no vale una línea.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Motivo {
    /// No tiene tres partes separadas por punto y coma.
    Partes,
    /// Falta el nombre de una estación.
    SinNombre,
    /// Los minutos no son un número entero.
    Minutos(String),
    /// Une una estación consigo misma.
    Bucle,
}

impl fmt::Display for ErrorRed {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "línea {}: ", self.linea)?;
        match &self.motivo {
            Motivo::Partes => write!(f, "se espera «estación ; estación ; minutos»"),
            Motivo::SinNombre => write!(f, "falta el nombre de una estación"),
            Motivo::Minutos(texto) => write!(f, "«{texto}» no son minutos"),
            Motivo::Bucle => write!(f, "el tramo empieza y acaba en la misma estación"),
        }
    }
}

impl std::error::Error for ErrorRed {}

impl Red {
    /// Una red sin estaciones.
    pub fn nueva() -> Self {
        Self::default()
    }

    /// Nombres de las estaciones, en el orden en que aparecieron.
    pub fn estaciones(&self) -> &[String] {
        &self.nombres
    }

    /// Une dos estaciones en los dos sentidos y las crea si hace falta.
    pub fn unir(&mut self, a: &str, b: &str, minutos: u32) {
        let (a, b) = (self.indice_o_nueva(a), self.indice_o_nueva(b));
        self.tramos[a].push(Tramo {
            destino: b,
            minutos,
        });
        self.tramos[b].push(Tramo {
            destino: a,
            minutos,
        });
    }

    pub(crate) fn indice(&self, nombre: &str) -> Option<usize> {
        self.indices.get(nombre).copied()
    }

    pub(crate) fn nombre(&self, indice: usize) -> &str {
        &self.nombres[indice]
    }

    pub(crate) fn tramos(&self, indice: usize) -> &[Tramo] {
        &self.tramos[indice]
    }

    fn indice_o_nueva(&mut self, nombre: &str) -> usize {
        if let Some(i) = self.indice(nombre) {
            return i;
        }
        let i = self.nombres.len();
        self.nombres.push(nombre.to_string());
        self.indices.insert(nombre.to_string(), i);
        self.tramos.push(Vec::new());
        i
    }
}

impl FromStr for Red {
    type Err = ErrorRed;

    /// Lee una línea por tramo. Ignora las vacías y las que empiezan por `#`.
    fn from_str(texto: &str) -> Result<Self, ErrorRed> {
        let mut red = Self::nueva();
        for (i, linea) in texto.lines().enumerate() {
            let linea = linea.trim();
            if linea.is_empty() || linea.starts_with('#') {
                continue;
            }
            let (a, b, minutos) = leer_tramo(linea).map_err(|motivo| ErrorRed {
                linea: i + 1,
                motivo,
            })?;
            red.unir(a, b, minutos);
        }
        Ok(red)
    }
}

fn leer_tramo(linea: &str) -> Result<(&str, &str, u32), Motivo> {
    let partes: Vec<&str> = linea.split(';').map(str::trim).collect();
    let [a, b, minutos] = partes[..] else {
        return Err(Motivo::Partes);
    };
    if a.is_empty() || b.is_empty() {
        return Err(Motivo::SinNombre);
    }
    if a == b {
        return Err(Motivo::Bucle);
    }
    let minutos = minutos
        .parse()
        .map_err(|_| Motivo::Minutos(minutos.to_string()))?;
    Ok((a, b, minutos))
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn dice_en_que_linea_esta_el_error() {
        for (texto, motivo) in [
            ("# mapa\nSol ; Luna", Motivo::Partes),
            ("# mapa\nSol ; ; 3", Motivo::SinNombre),
            ("# mapa\nSol ; Sol ; 3", Motivo::Bucle),
            (
                "# mapa\nSol ; Luna ; -3",
                Motivo::Minutos(String::from("-3")),
            ),
        ] {
            let esperado = ErrorRed { linea: 2, motivo };
            assert_eq!(texto.parse::<Red>().unwrap_err(), esperado);
        }
    }

    #[test]
    fn una_estacion_repetida_es_la_misma() {
        let red: Red = "a ; b ; 1\nb ; c ; 1\na ; c ; 5".parse().unwrap();
        assert_eq!(red.estaciones(), ["a", "b", "c"]);
        assert_eq!(red.tramos(0).len(), 2);
    }
}
