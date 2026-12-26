//! De un texto en SQL a unas filas: leer, planear y ejecutar.

mod ejecutar;
mod leer;
mod plan;

pub use leer::{Condicion, Consulta, Operador};
pub use plan::Plan;

use std::collections::BTreeMap;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Valor {
    Numero(i64),
    Texto(String),
}

impl fmt::Display for Valor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Numero(n) => write!(f, "{n}"),
            Self::Texto(t) => write!(f, "{t}"),
        }
    }
}

impl From<i64> for Valor {
    fn from(n: i64) -> Self {
        Self::Numero(n)
    }
}

impl From<&str> for Valor {
    fn from(t: &str) -> Self {
        Self::Texto(t.to_string())
    }
}

pub type Fila = Vec<Valor>;

/// Una tabla en memoria con índices opcionales por columna.
#[derive(Default)]
pub struct Tabla {
    pub columnas: Vec<String>,
    pub filas: Vec<Fila>,
    indices: BTreeMap<usize, BTreeMap<Valor, Vec<usize>>>,
}

impl Tabla {
    pub fn nueva(columnas: &[&str], filas: Vec<Fila>) -> Self {
        Self {
            columnas: columnas.iter().map(|c| c.to_string()).collect(),
            filas,
            indices: BTreeMap::new(),
        }
    }

    pub fn con_indice(mut self, columna: &str) -> Self {
        if let Some(c) = self.columnas.iter().position(|x| x == columna) {
            let mut indice: BTreeMap<Valor, Vec<usize>> = BTreeMap::new();
            for (i, fila) in self.filas.iter().enumerate() {
                indice.entry(fila[c].clone()).or_default().push(i);
            }
            self.indices.insert(c, indice);
        }
        self
    }
}

#[derive(Default)]
pub struct Catalogo {
    tablas: BTreeMap<String, Tabla>,
}

impl Catalogo {
    pub fn anadir(&mut self, nombre: &str, tabla: Tabla) {
        self.tablas.insert(nombre.to_string(), tabla);
    }

    /// Lee la consulta y elige cómo resolverla.
    pub fn planear(&self, sql: &str) -> Result<Plan, String> {
        plan::planear(self, &leer::leer(sql)?)
    }

    pub fn consultar(&self, sql: &str) -> Result<Vec<Fila>, String> {
        Ok(ejecutar::ejecutar(self, &self.planear(sql)?).collect())
    }
}
