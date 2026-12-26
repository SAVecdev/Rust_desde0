//! El mismo recetario, después de la auditoría.
use crate::{Peticion, Recetario, Respuesta};
use argon2::{Algorithm, Argon2, Params, Version};
use std::collections::HashMap;
use std::fs;
use std::io;
use std::path::PathBuf;
use std::time::{Duration, Instant};
use subtle::ConstantTimeEq;

const DURA: Duration = Duration::from_secs(30 * 60);
const INTENTOS: u32 = 5;
const ESPERA: Duration = Duration::from_secs(60);
const NO_ENTRA: &str = "el nombre o la clave no son correctos";

/// Lo que se guarda de una clave. Con esto no se puede entrar.
struct Guardada {
    sal: [u8; 16],
    huella: [u8; 32],
}

struct Sesion {
    quien: String,
    caduca: Instant,
}

struct Receta {
    autor: String,
    texto: String,
}

pub struct Corregido {
    fotos: PathBuf,
    personas: HashMap<String, Guardada>,
    sesiones: HashMap<String, Sesion>,
    fallidos: HashMap<String, (u32, Instant)>,
    recetas: Vec<Receta>,
    /// Una persona que no existe, para tardar lo mismo cuando no existe nadie.
    nadie: Guardada,
}

fn huella(clave: &str, sal: &[u8; 16]) -> [u8; 32] {
    let mut h = [0; 32];
    // 19 MiB y 2 vueltas: el mínimo que recomienda OWASP para Argon2id.
    let ajustes = Params::new(19 * 1024, 2, 1, Some(32)).expect("ajustes fijos y válidos");
    Argon2::new(Algorithm::Argon2id, Version::V0x13, ajustes)
        .hash_password_into(clave.as_bytes(), sal, &mut h)
        .expect("la sal y la salida tienen medidas válidas");
    h
}

impl Guardada {
    fn nueva(clave: &str) -> io::Result<Self> {
        let mut sal = [0; 16];
        getrandom::fill(&mut sal).map_err(io::Error::other)?;
        Ok(Guardada {
            sal,
            huella: huella(clave, &sal),
        })
    }
    fn es(&self, clave: &str) -> bool {
        self.huella.ct_eq(&huella(clave, &self.sal)).into()
    }
}

/// Una sesión que no se puede adivinar: 256 bits al azar.
fn ficha() -> io::Result<String> {
    let mut b = [0u8; 32];
    getrandom::fill(&mut b).map_err(io::Error::other)?;
    Ok(b.iter().map(|b| format!("{b:02x}")).collect())
}

/// Para meter un texto ajeno dentro de HTML.
fn inofensivo(texto: &str) -> String {
    let mut s = String::with_capacity(texto.len());
    for c in texto.chars() {
        match c {
            '&' => s.push_str("&amp;"),
            '<' => s.push_str("&lt;"),
            '>' => s.push_str("&gt;"),
            '"' => s.push_str("&quot;"),
            '\'' => s.push_str("&#39;"),
            _ => s.push(c),
        }
    }
    s
}

/// Solo letras, números, guiones y un punto. No se limpia: se acepta o no.
fn nombre_de_foto(n: &str) -> Option<&str> {
    let (base, extension) = n.split_once('.')?;
    let bien = |s: &str| {
        !s.is_empty()
            && s.bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    };
    (n.len() <= 60 && bien(base) && matches!(extension, "jpg" | "png" | "txt")).then_some(n)
}

impl Corregido {
    pub fn nuevo(fotos: PathBuf) -> io::Result<Self> {
        Ok(Corregido {
            fotos,
            personas: HashMap::new(),
            sesiones: HashMap::new(),
            fallidos: HashMap::new(),
            recetas: Vec::new(),
            nadie: Guardada::nueva(&ficha()?)?,
        })
    }

    fn alta(&mut self, p: &Peticion) -> io::Result<Respuesta> {
        let (nombre, clave) = (p.dato("nombre"), p.dato("clave"));
        if !(1..=40).contains(&nombre.chars().count()) || !(12..=200).contains(&clave.len()) {
            return Ok(Respuesta::nueva(
                400,
                "nombre de 1 a 40 letras y clave de 12 a 200",
            ));
        }
        if self.personas.contains_key(nombre) {
            return Ok(Respuesta::nueva(409, "elige otro nombre"));
        }
        self.personas.insert(nombre.into(), Guardada::nueva(clave)?);
        Ok(Respuesta::nueva(200, "hecho"))
    }

    fn entrar(&mut self, p: &Peticion) -> io::Result<Respuesta> {
        let (nombre, clave) = (p.dato("nombre"), p.dato("clave"));
        if nombre.len() > 200 || clave.len() > 200 {
            return Ok(Respuesta::nueva(400, NO_ENTRA));
        }
        self.fallidos
            .retain(|_, (_, desde)| desde.elapsed() < ESPERA);
        if self
            .fallidos
            .get(nombre)
            .is_some_and(|(n, _)| *n >= INTENTOS)
        {
            return Ok(Respuesta::nueva(
                429,
                "demasiados intentos, espera un minuto",
            ));
        }
        // Se calcula siempre, exista o no, y se contesta siempre lo mismo.
        let existe = self.personas.get(nombre);
        let coincide = existe.unwrap_or(&self.nadie).es(clave);
        if existe.is_none() || !coincide {
            self.fallidos
                .entry(nombre.into())
                .or_insert((0, Instant::now()))
                .0 += 1;
            return Ok(Respuesta::nueva(401, NO_ENTRA));
        }
        self.fallidos.remove(nombre);
        self.sesiones.retain(|_, s| s.caduca > Instant::now());
        let sesion = ficha()?;
        let datos = Sesion {
            quien: nombre.into(),
            caduca: Instant::now() + DURA,
        };
        self.sesiones.insert(sesion.clone(), datos);
        Ok(Respuesta {
            sesion: Some(sesion),
            ..Respuesta::nueva(200, "hola")
        })
    }

    fn quien(&self, p: &Peticion) -> Option<String> {
        let s = self.sesiones.get(p.sesion.as_deref()?)?;
        (s.caduca > Instant::now()).then(|| s.quien.clone())
    }

    fn privado(&mut self, yo: String, p: &Peticion) -> io::Result<Respuesta> {
        Ok(match p.camino.as_str() {
            "/guardar" => {
                let texto = p.dato("texto");
                if texto.len() > 10_000 || self.recetas.len() >= 10_000 {
                    return Ok(Respuesta::nueva(413, "demasiado"));
                }
                self.recetas.push(Receta {
                    autor: yo,
                    texto: texto.into(),
                });
                Respuesta::nueva(200, (self.recetas.len() - 1).to_string())
            }
            "/receta" => {
                let receta = p
                    .dato("numero")
                    .parse()
                    .ok()
                    .and_then(|n: usize| self.recetas.get(n));
                // La ajena y la que no existe reciben la misma respuesta.
                match receta.filter(|r| r.autor == yo) {
                    Some(r) => {
                        let (autor, texto) = (inofensivo(&r.autor), inofensivo(&r.texto));
                        Respuesta::nueva(200, format!("<h1>De {autor}</h1><p>{texto}</p>"))
                    }
                    None => Respuesta::nueva(404, "no está"),
                }
            }
            "/foto" => match nombre_de_foto(p.dato("nombre")) {
                Some(n) => match fs::read_to_string(self.fotos.join(n)) {
                    Ok(t) => Respuesta::nueva(200, t),
                    Err(e) if e.kind() == io::ErrorKind::NotFound => {
                        Respuesta::nueva(404, "no está")
                    }
                    Err(e) => return Err(e),
                },
                None => Respuesta::nueva(400, "ese nombre no vale"),
            },
            _ => Respuesta::nueva(404, "no hay nada aquí"),
        })
    }
}

impl Recetario for Corregido {
    fn atender(&mut self, p: &Peticion) -> Respuesta {
        let r = match (p.camino.as_str(), self.quien(p)) {
            ("/alta", _) => self.alta(p),
            ("/entrar", _) => self.entrar(p),
            (_, Some(yo)) => self.privado(yo, p),
            (_, None) => Ok(Respuesta::nueva(401, "entra primero")),
        };
        r.unwrap_or_else(|e| {
            // El detalle, para quien mantiene el programa. Fuera, nada.
            eprintln!("fallo en {:?}: {e}", p.camino);
            Respuesta::nueva(500, "algo ha ido mal")
        })
    }
}
