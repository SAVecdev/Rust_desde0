//! Un recetario familiar con dos cuerpos: uno con agujeros y otro corregido.
//!
//! El primero existe para practicar en tu propio equipo. No lo pongas en una red.
pub mod corregido;
pub mod http;
pub mod vulnerable;

use std::collections::HashMap;

/// Lo que llega, ya separado en partes.
#[derive(Debug, Default, Clone)]
pub struct Peticion {
    pub camino: String,
    pub datos: HashMap<String, String>,
    pub sesion: Option<String>,
}

#[derive(Debug, PartialEq)]
pub struct Respuesta {
    pub codigo: u16,
    pub cuerpo: String,
    pub sesion: Option<String>,
}

impl Respuesta {
    pub fn nueva(codigo: u16, cuerpo: impl Into<String>) -> Self {
        Respuesta {
            codigo,
            cuerpo: cuerpo.into(),
            sesion: None,
        }
    }
}

/// Las dos versiones ofrecen lo mismo por fuera.
pub trait Recetario {
    fn atender(&mut self, p: &Peticion) -> Respuesta;
}

impl Peticion {
    pub fn a(camino: &str) -> Self {
        Peticion {
            camino: camino.into(),
            ..Default::default()
        }
    }
    pub fn con(mut self, clave: &str, valor: impl Into<String>) -> Self {
        self.datos.insert(clave.into(), valor.into());
        self
    }
    pub fn como(mut self, sesion: &str) -> Self {
        self.sesion = Some(sesion.into());
        self
    }
    pub fn dato(&self, clave: &str) -> &str {
        self.datos.get(clave).map_or("", String::as_str)
    }
}
