use crate::{Dinero, Fecha};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use thiserror::Error;

/// Un gasto apuntado.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Gasto {
    /// Número que lo identifica. No se reutiliza.
    pub id: u32,
    /// Día en que se hizo.
    pub fecha: Fecha,
    /// Cuánto costó.
    pub importe: Dinero,
    /// Grupo al que pertenece, en minúsculas.
    pub categoria: String,
    /// Texto libre. Puede faltar en archivos antiguos.
    #[serde(default)]
    pub nota: String,
}

/// Por qué no se pudo cambiar el cuaderno.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[non_exhaustive]
pub enum ErrorGasto {
    /// Un gasto de cero no es un gasto.
    #[error("el importe debe ser mayor que cero")]
    ImporteCero,
    /// Toda anotación necesita una categoría.
    #[error("falta la categoría")]
    SinCategoria,
    /// Ese número no está en el cuaderno.
    #[error("no hay ningún gasto con el número {0}")]
    NoExiste(u32),
}

/// Todos los gastos, en el orden en que se apuntaron.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Cuaderno {
    siguiente_id: u32,
    gastos: Vec<Gasto>,
}

impl Default for Cuaderno {
    fn default() -> Self {
        Self {
            siguiente_id: 1,
            gastos: Vec::new(),
        }
    }
}

impl Cuaderno {
    /// Un cuaderno en blanco.
    pub fn nuevo() -> Self {
        Self::default()
    }

    /// Todos los gastos.
    pub fn gastos(&self) -> &[Gasto] {
        &self.gastos
    }

    /// Apunta un gasto y devuelve su número.
    ///
    /// # Errors
    ///
    /// Falla si el importe es cero o la categoría está vacía. En ese caso el
    /// cuaderno no cambia.
    pub fn anadir(
        &mut self,
        fecha: Fecha,
        importe: Dinero,
        categoria: &str,
        nota: &str,
    ) -> Result<u32, ErrorGasto> {
        if importe.es_cero() {
            return Err(ErrorGasto::ImporteCero);
        }
        let categoria = categoria.trim().to_lowercase();
        if categoria.is_empty() {
            return Err(ErrorGasto::SinCategoria);
        }
        let id = self.siguiente_id;
        self.gastos.push(Gasto {
            id,
            fecha,
            importe,
            categoria,
            nota: nota.trim().to_string(),
        });
        self.siguiente_id += 1;
        Ok(id)
    }

    /// Borra un gasto y lo devuelve.
    ///
    /// # Errors
    ///
    /// Falla si no existe ese número.
    pub fn borrar(&mut self, id: u32) -> Result<Gasto, ErrorGasto> {
        let posicion = self
            .gastos
            .iter()
            .position(|g| g.id == id)
            .ok_or(ErrorGasto::NoExiste(id))?;
        Ok(self.gastos.remove(posicion))
    }

    /// Suma los gastos que cumplen una condición.
    pub fn total(&self, cumple: impl Fn(&Gasto) -> bool) -> Dinero {
        self.gastos
            .iter()
            .filter(|g| cumple(g))
            .map(|g| g.importe)
            .sum()
    }

    /// Total por categoría de los gastos que cumplen una condición.
    pub fn resumen(&self, cumple: impl Fn(&Gasto) -> bool) -> BTreeMap<&str, Dinero> {
        let mut grupos: BTreeMap<&str, Vec<Dinero>> = BTreeMap::new();
        for g in self.gastos.iter().filter(|g| cumple(g)) {
            grupos.entry(&g.categoria).or_default().push(g.importe);
        }
        grupos
            .into_iter()
            .map(|(categoria, importes)| (categoria, importes.into_iter().sum()))
            .collect()
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn fecha() -> Fecha {
        "2026-12-26".parse().unwrap()
    }

    #[test]
    fn los_numeros_no_se_reutilizan() {
        let mut c = Cuaderno::nuevo();
        let uno = c.anadir(fecha(), Dinero::centimos(5), "a", "").unwrap();
        c.borrar(uno).unwrap();
        let dos = c.anadir(fecha(), Dinero::centimos(5), "a", "").unwrap();
        assert_ne!(uno, dos);
    }

    #[test]
    fn un_rechazo_no_cambia_nada() {
        let mut c = Cuaderno::nuevo();
        assert_eq!(
            c.anadir(fecha(), Dinero::centimos(0), "a", ""),
            Err(ErrorGasto::ImporteCero)
        );
        assert_eq!(
            c.anadir(fecha(), Dinero::centimos(1), "  ", ""),
            Err(ErrorGasto::SinCategoria)
        );
        assert_eq!(c.borrar(9), Err(ErrorGasto::NoExiste(9)));
        assert_eq!(c, Cuaderno::nuevo());
    }

    #[test]
    fn agrupa_sin_distinguir_mayusculas() {
        let mut c = Cuaderno::nuevo();
        c.anadir(fecha(), Dinero::centimos(100), "Comida", "")
            .unwrap();
        c.anadir(fecha(), Dinero::centimos(50), " comida ", "")
            .unwrap();
        c.anadir(fecha(), Dinero::centimos(7), "ocio", "").unwrap();
        let resumen: Vec<_> = c.resumen(|_| true).into_iter().collect();
        assert_eq!(
            resumen,
            [
                ("comida", Dinero::centimos(150)),
                ("ocio", Dinero::centimos(7))
            ]
        );
    }
}
