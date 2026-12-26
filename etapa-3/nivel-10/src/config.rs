//! Configuración desde variables de entorno.

use anyhow::{Context, Result};
use std::net::SocketAddr;

#[derive(Debug, PartialEq, Eq)]
pub struct Config {
    pub direccion: SocketAddr,
    pub base: String,
}

impl Config {
    /// Lee la configuración con `leer`, que en `main` es el entorno y en las
    /// pruebas, lo que haga falta.
    ///
    /// # Errors
    ///
    /// Falla si la dirección no tiene la forma `127.0.0.1:3000`.
    pub fn leer(leer: impl Fn(&str) -> Option<String>) -> Result<Self> {
        let direccion =
            leer("BIBLIOTECA_DIRECCION").unwrap_or_else(|| String::from("127.0.0.1:3000"));
        Ok(Self {
            direccion: direccion
                .parse()
                .with_context(|| format!("BIBLIOTECA_DIRECCION: «{direccion}» no es válida"))?,
            base: leer("BIBLIOTECA_BASE").unwrap_or_else(|| String::from("sqlite://biblioteca.db")),
        })
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn valores_por_defecto_y_errores_claros() {
        let c = Config::leer(|_| None).unwrap();
        assert_eq!(c.direccion.port(), 3000);
        assert!(c.direccion.ip().is_loopback());
        let e = Config::leer(|n| (n == "BIBLIOTECA_DIRECCION").then(|| "aquí".into())).unwrap_err();
        assert!(e.to_string().contains("«aquí»"));
    }
}
