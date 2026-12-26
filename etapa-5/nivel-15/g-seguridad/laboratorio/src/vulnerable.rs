//! Ocho agujeros en ochenta líneas. Intenta encontrarlos antes de leer el capítulo.
use crate::{Peticion, Recetario, Respuesta};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

pub struct Vulnerable {
    fotos: PathBuf,
    personas: HashMap<String, String>,
    sesiones: HashMap<String, String>,
    recetas: Vec<(String, String)>,
    siguiente: u32,
}

impl Vulnerable {
    pub fn nuevo(fotos: PathBuf) -> Self {
        Vulnerable {
            fotos,
            personas: HashMap::new(),
            sesiones: HashMap::new(),
            recetas: Vec::new(),
            siguiente: 1000,
        }
    }
}

impl Recetario for Vulnerable {
    fn atender(&mut self, p: &Peticion) -> Respuesta {
        let quien = p
            .sesion
            .as_ref()
            .and_then(|s| self.sesiones.get(s))
            .cloned();
        match (p.camino.as_str(), quien) {
            ("/alta", _) => {
                self.personas
                    .insert(p.dato("nombre").into(), p.dato("clave").into());
                Respuesta::nueva(200, "hecho")
            }
            ("/entrar", _) => match self.personas.get(p.dato("nombre")) {
                None => Respuesta::nueva(401, "no conocemos a nadie con ese nombre"),
                Some(c) if c != p.dato("clave") => Respuesta::nueva(401, "esa no es tu clave"),
                Some(_) => {
                    self.siguiente += 1;
                    let sesion = self.siguiente.to_string();
                    self.sesiones
                        .insert(sesion.clone(), p.dato("nombre").into());
                    Respuesta {
                        sesion: Some(sesion),
                        ..Respuesta::nueva(200, "hola")
                    }
                }
            },
            ("/guardar", Some(yo)) => {
                self.recetas.push((yo, p.dato("texto").into()));
                Respuesta::nueva(200, (self.recetas.len() - 1).to_string())
            }
            ("/receta", Some(_)) => {
                let numero: usize = p.dato("numero").parse().unwrap_or(usize::MAX);
                match self.recetas.get(numero) {
                    Some((autor, texto)) => {
                        Respuesta::nueva(200, format!("<h1>De {autor}</h1><p>{texto}</p>"))
                    }
                    None => Respuesta::nueva(404, "no está"),
                }
            }
            ("/foto", Some(_)) => {
                let ruta = self.fotos.join(p.dato("nombre"));
                match fs::read_to_string(&ruta) {
                    Ok(t) => Respuesta::nueva(200, t),
                    Err(e) => Respuesta::nueva(500, format!("{}: {e}", ruta.display())),
                }
            }
            (_, None) => Respuesta::nueva(401, "entra primero"),
            _ => Respuesta::nueva(404, "no hay nada aquí"),
        }
    }
}
