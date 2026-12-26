use crate::tareas::{Tareas, esperar};
use crate::{Linea, Orden, analizar, lanzar};
use std::env;
use std::error::Error;
use std::io::{self, Write};

/// Qué hacer después de una línea.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Siguiente {
    Seguir,
    Salir(u8),
}

/// Lo que el intérprete recuerda entre una línea y la siguiente.
#[derive(Debug, Default)]
pub struct Sesion {
    tareas: Tareas,
    codigo: i32,
}

impl Sesion {
    pub fn nueva() -> Self {
        Self::default()
    }

    /// El código de salida de la última línea.
    pub fn codigo(&self) -> i32 {
        self.codigo
    }

    /// Ejecuta una línea. Los errores se cuentan en `avisos` y no detienen
    /// la sesión.
    pub fn ejecutar(&mut self, texto: &str, avisos: &mut dyn Write) -> io::Result<Siguiente> {
        for (tarea, codigo) in self.tareas.recoger()? {
            writeln!(
                avisos,
                "[{}] terminada ({codigo}): {}",
                tarea.numero, tarea.texto
            )?;
        }
        match self.intentar(texto, avisos) {
            Ok(Siguiente::Seguir) => Ok(Siguiente::Seguir),
            Ok(salir) => Ok(salir),
            Err(e) => {
                writeln!(avisos, "concha: {e}")?;
                self.codigo = 2;
                Ok(Siguiente::Seguir)
            }
        }
    }

    fn intentar(
        &mut self,
        texto: &str,
        avisos: &mut dyn Write,
    ) -> Result<Siguiente, Box<dyn Error>> {
        let Some(linea) = analizar(texto)? else {
            return Ok(Siguiente::Seguir);
        };
        if let [orden] = &linea.ordenes[..]
            && let Some(siguiente) = self.propia(orden)?
        {
            return Ok(siguiente);
        }
        self.externa(&linea, texto, avisos)?;
        Ok(Siguiente::Seguir)
    }

    fn externa(
        &mut self,
        linea: &Linea,
        texto: &str,
        avisos: &mut dyn Write,
    ) -> Result<(), Box<dyn Error>> {
        let hijos = lanzar(linea)?;
        if linea.en_segundo_plano {
            let numero = self.tareas.anadir(texto.trim().to_string(), hijos);
            writeln!(avisos, "[{numero}] en segundo plano")?;
            self.codigo = 0;
        } else {
            self.codigo = esperar(hijos)?;
        }
        Ok(())
    }

    /// Las órdenes que tiene que hacer el propio intérprete. `None` si no
    /// es una de ellas.
    fn propia(&mut self, orden: &Orden) -> Result<Option<Siguiente>, Box<dyn Error>> {
        let argumentos: Vec<&str> = orden.argumentos.iter().map(String::as_str).collect();
        let mut codigo = 0;
        match (orden.programa.as_str(), &argumentos[..]) {
            // Un proceso hijo cambiaría su carpeta, no la nuestra.
            ("ir", [carpeta]) => {
                env::set_current_dir(carpeta).map_err(|e| format!("{carpeta}: {e}"))?
            }
            ("donde", []) => println!("{}", env::current_dir()?.display()),
            ("tareas", []) => {
                for tarea in self.tareas.iter() {
                    println!("[{}] {}", tarea.numero, tarea.texto);
                }
            }
            ("esperar", [n]) => {
                codigo = self
                    .tareas
                    .esperar(n.parse()?)?
                    .ok_or_else(|| format!("no hay ninguna tarea {n}"))?;
            }
            ("matar", [n]) => {
                if !self.tareas.matar(n.parse()?)? {
                    return Err(format!("no hay ninguna tarea {n}").into());
                }
            }
            ("salir", []) => return Ok(Some(Siguiente::Salir(self.codigo as u8))),
            ("salir", [n]) => return Ok(Some(Siguiente::Salir(n.parse()?))),
            ("ir" | "donde" | "tareas" | "esperar" | "matar" | "salir", _) => {
                return Err(format!("uso incorrecto de `{}`", orden.programa).into());
            }
            _ => return Ok(None),
        }
        self.codigo = codigo;
        Ok(Some(Siguiente::Seguir))
    }
}
