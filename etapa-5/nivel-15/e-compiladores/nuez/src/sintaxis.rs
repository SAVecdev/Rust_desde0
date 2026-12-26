//! De las piezas al árbol. Un analizador descendente escrito a mano.
use crate::error::{Error, Zona};
use crate::lexico::{Pieza, piezas};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Operador {
    Suma,
    Resta,
    Por,
    Entre,
    Resto,
    Igual,
    Distinto,
    Menor,
    MenorIgual,
    Mayor,
    MayorIgual,
    Y,
    O,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tipo {
    Entero,
    Logico,
    Nada,
}

/// Un nodo del árbol y el trozo de texto del que salió.
#[derive(Debug, Clone, PartialEq)]
pub struct Nodo<T> {
    pub es: T,
    pub zona: Zona,
}

pub type Expresion = Nodo<E>;

#[derive(Debug, Clone, PartialEq)]
pub enum E {
    Numero(i64),
    Logico(bool),
    Variable(String),
    Menos(Box<Expresion>),
    No(Box<Expresion>),
    Binaria(Operador, Box<Expresion>, Box<Expresion>),
    Llamada(String, Vec<Expresion>),
    Si(Box<Expresion>, Bloque, Option<Bloque>),
}

pub type Sentencia = Nodo<S>;

#[derive(Debug, Clone, PartialEq)]
pub enum S {
    Sea(String, Option<Tipo>, Expresion),
    Cambiar(String, Expresion),
    Mientras(Expresion, Bloque),
    Escribe(Expresion),
    Devuelve(Option<Expresion>),
    Suelta(Expresion),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Bloque {
    pub sentencias: Vec<Sentencia>,
    /// La última expresión sin punto y coma: lo que vale el bloque.
    pub valor: Option<Box<Expresion>>,
    pub zona: Zona,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Funcion {
    pub nombre: Nodo<String>,
    pub parametros: Vec<(Nodo<String>, Option<Tipo>)>,
    pub devuelve: Option<Tipo>,
    pub cuerpo: Bloque,
}

type Res<T> = Result<T, Error>;

struct Lector<'t> {
    piezas: Vec<(Pieza<'t>, Zona)>,
    i: usize,
    errores: Vec<Error>,
    hondura: usize,
}

/// Paréntesis y bloques dentro de otros. Sin tope, un texto hostil agota la pila.
const HONDURA_MAXIMA: usize = 200;

pub fn leer(texto: &str) -> Result<Vec<Funcion>, Vec<Error>> {
    let mut l = Lector::nuevo(texto)?;
    let mut funciones = Vec::new();
    while l.mira() != Pieza::Fin {
        match l.funcion() {
            Ok(f) => funciones.push(f),
            Err(e) => {
                l.errores.push(e);
                l.saltar_hasta_funcion();
            }
        }
    }
    if l.errores.is_empty() {
        Ok(funciones)
    } else {
        Err(l.errores)
    }
}

/// Lee una sola expresión, para la calculadora.
pub fn leer_expresion(texto: &str) -> Result<Expresion, Vec<Error>> {
    let mut l = Lector::nuevo(texto)?;
    let e = l.expresion(0).map_err(|e| vec![e])?;
    match l.mira() {
        Pieza::Fin => Ok(e),
        _ => Err(vec![l.esperaba("el final")]),
    }
}

fn nombre_de(p: Pieza<'_>) -> String {
    match p {
        Pieza::Numero(n) => format!("el número {n}"),
        Pieza::Nombre(t) | Pieza::Palabra(t) | Pieza::Signo(t) => format!("«{t}»"),
        Pieza::Fin => "el final".into(),
    }
}

/// Con cuánta fuerza tira un operador de lo que tiene a cada lado.
fn fuerza(signo: &str) -> Option<(Operador, u8, u8)> {
    use Operador::*;
    Some(match signo {
        "||" => (O, 1, 2),
        "&&" => (Y, 3, 4),
        "==" => (Igual, 5, 6),
        "!=" => (Distinto, 5, 6),
        "<" => (Menor, 5, 6),
        "<=" => (MenorIgual, 5, 6),
        ">" => (Mayor, 5, 6),
        ">=" => (MayorIgual, 5, 6),
        "+" => (Suma, 7, 8),
        "-" => (Resta, 7, 8),
        "*" => (Por, 9, 10),
        "/" => (Entre, 9, 10),
        "%" => (Resto, 9, 10),
        _ => return None,
    })
}
const FUERZA_UNARIA: u8 = 11;

impl<'t> Lector<'t> {
    fn nuevo(texto: &'t str) -> Result<Self, Vec<Error>> {
        Ok(Self {
            piezas: piezas(texto)?,
            i: 0,
            errores: Vec::new(),
            hondura: 0,
        })
    }

    fn mira(&self) -> Pieza<'t> {
        self.piezas[self.i].0
    }

    fn zona(&self) -> Zona {
        self.piezas[self.i].1.clone()
    }

    /// Dónde acaba lo último que se ha leído.
    fn hasta(&self) -> usize {
        self.piezas[self.i.saturating_sub(1)].1.end
    }

    fn avanza(&mut self) -> Pieza<'t> {
        let p = self.mira();
        if p != Pieza::Fin {
            self.i += 1;
        }
        p
    }

    fn si_es(&mut self, p: Pieza<'_>) -> bool {
        let es = self.mira() == p;
        if es {
            self.i += 1;
        }
        es
    }

    fn esperaba(&self, que: &str) -> Error {
        let hay = nombre_de(self.mira());
        Error::new(format!("esperaba {que} y encontré {hay}"), self.zona())
    }

    fn exige(&mut self, signo: &str) -> Res<()> {
        if self.si_es(Pieza::Signo(signo)) {
            Ok(())
        } else {
            Err(self.esperaba(&format!("«{signo}»")))
        }
    }

    fn nombre(&mut self, para: &str) -> Res<Nodo<String>> {
        let zona = self.zona();
        match self.mira() {
            Pieza::Nombre(n) => {
                self.i += 1;
                Ok(Nodo {
                    es: n.to_string(),
                    zona,
                })
            }
            _ => Err(self.esperaba(para)),
        }
    }

    fn tipo(&mut self) -> Res<Tipo> {
        let tipo = match self.mira() {
            Pieza::Palabra("Entero") => Tipo::Entero,
            Pieza::Palabra("Logico") => Tipo::Logico,
            Pieza::Palabra("Nada") => Tipo::Nada,
            _ => return Err(self.esperaba("un tipo")),
        };
        self.i += 1;
        Ok(tipo)
    }

    fn funcion(&mut self) -> Res<Funcion> {
        if !self.si_es(Pieza::Palabra("fun")) {
            return Err(self.esperaba("«fun»"));
        }
        let nombre = self.nombre("el nombre de la función")?;
        self.exige("(")?;
        let mut parametros = Vec::new();
        while !self.si_es(Pieza::Signo(")")) {
            let p = self.nombre("el nombre de un parámetro")?;
            let tipo = if self.si_es(Pieza::Signo(":")) {
                Some(self.tipo()?)
            } else {
                None
            };
            parametros.push((p, tipo));
            if !self.si_es(Pieza::Signo(",")) && self.mira() != Pieza::Signo(")") {
                return Err(self.esperaba("«,» o «)»"));
            }
        }
        let devuelve = if self.si_es(Pieza::Signo("->")) {
            Some(self.tipo()?)
        } else {
            None
        };
        let cuerpo = self.bloque()?;
        Ok(Funcion {
            nombre,
            parametros,
            devuelve,
            cuerpo,
        })
    }

    fn bloque(&mut self) -> Res<Bloque> {
        let inicio = self.zona().start;
        self.exige("{")?;
        self.hondura += 1;
        if self.hondura > HONDURA_MAXIMA {
            return Err(Error::new(
                "demasiados bloques uno dentro de otro",
                self.zona(),
            ));
        }
        let (nivel, mut sentencias, mut valor) = (self.hondura, Vec::new(), None);
        while !self.si_es(Pieza::Signo("}")) {
            if self.mira() == Pieza::Fin {
                return Err(Error::new(
                    "falta cerrar este bloque con «}»",
                    inicio..inicio + 1,
                ));
            }
            match self.sentencia() {
                Ok(Paso::Sentencia(s)) => sentencias.push(s),
                Ok(Paso::Valor(v)) => {
                    valor = Some(Box::new(v));
                    self.exige("}")?;
                    break;
                }
                // Apuntamos el error y seguimos en la sentencia siguiente.
                Err(e) => {
                    self.errores.push(e);
                    self.hondura = nivel;
                    self.saltar_sentencia();
                }
            }
        }
        self.hondura -= 1;
        Ok(Bloque {
            sentencias,
            valor,
            zona: inicio..self.hasta(),
        })
    }

    fn saltar_sentencia(&mut self) {
        let mut abiertas = 0;
        loop {
            match self.mira() {
                Pieza::Fin => return,
                Pieza::Signo("{") => abiertas += 1,
                Pieza::Signo("}") if abiertas == 0 => return,
                Pieza::Signo("}") => abiertas -= 1,
                Pieza::Signo(";") if abiertas == 0 => {
                    self.i += 1;
                    return;
                }
                _ => {}
            }
            self.i += 1;
        }
    }

    fn saltar_hasta_funcion(&mut self) {
        self.hondura = 0;
        loop {
            self.avanza();
            if matches!(self.mira(), Pieza::Palabra("fun") | Pieza::Fin) {
                return;
            }
        }
    }

    fn sentencia(&mut self) -> Res<Paso> {
        let inicio = self.zona().start;
        let siguiente = self.piezas.get(self.i + 1).map(|p| p.0);
        let es = match self.mira() {
            Pieza::Palabra("sea") => {
                self.i += 1;
                let nombre = self.nombre("el nombre de la variable")?.es;
                let tipo = if self.si_es(Pieza::Signo(":")) {
                    Some(self.tipo()?)
                } else {
                    None
                };
                self.exige("=")?;
                S::Sea(nombre, tipo, self.expresion(0)?)
            }
            Pieza::Palabra("escribe") => {
                self.i += 1;
                S::Escribe(self.expresion(0)?)
            }
            Pieza::Palabra("devuelve") => {
                self.i += 1;
                let vacio = self.mira() == Pieza::Signo(";");
                S::Devuelve(if vacio {
                    None
                } else {
                    Some(self.expresion(0)?)
                })
            }
            Pieza::Palabra("mientras") => {
                self.i += 1;
                let condicion = self.expresion(0)?;
                let cuerpo = self.bloque()?;
                return Ok(Paso::Sentencia(Nodo {
                    es: S::Mientras(condicion, cuerpo),
                    zona: inicio..self.hasta(),
                }));
            }
            Pieza::Nombre(n) if siguiente == Some(Pieza::Signo("=")) => {
                self.i += 2;
                S::Cambiar(n.to_string(), self.expresion(0)?)
            }
            _ => {
                let e = self.expresion(0)?;
                if self.mira() == Pieza::Signo("}") {
                    return Ok(Paso::Valor(e));
                }
                if matches!(e.es, E::Si(..)) && self.mira() != Pieza::Signo(";") {
                    let zona = e.zona.clone();
                    return Ok(Paso::Sentencia(Nodo {
                        es: S::Suelta(e),
                        zona,
                    }));
                }
                S::Suelta(e)
            }
        };
        let zona = inicio..self.hasta();
        self.exige(";")?;
        Ok(Paso::Sentencia(Nodo { es, zona }))
    }

    /// Lee una expresión cuyos operadores tiren al menos con fuerza `minima`.
    fn expresion(&mut self, minima: u8) -> Res<Expresion> {
        self.hondura += 1;
        if self.hondura > HONDURA_MAXIMA {
            return Err(Error::new("expresión demasiado enredada", self.zona()));
        }
        let mut izquierda = self.principio()?;
        while let Pieza::Signo(signo) = self.mira() {
            let Some((op, izq, der)) = fuerza(signo) else {
                break;
            };
            if izq < minima {
                break;
            }
            self.i += 1;
            let derecha = self.expresion(der)?;
            let zona = izquierda.zona.start..derecha.zona.end;
            izquierda = Nodo {
                es: E::Binaria(op, Box::new(izquierda), Box::new(derecha)),
                zona,
            };
        }
        self.hondura -= 1;
        Ok(izquierda)
    }

    /// Lo que puede ir delante: un número, un nombre, un paréntesis…
    fn principio(&mut self) -> Res<Expresion> {
        let zona = self.zona();
        let es = match self.mira() {
            Pieza::Numero(n) => {
                self.i += 1;
                E::Numero(n)
            }
            Pieza::Palabra(p @ ("cierto" | "falso")) => {
                self.i += 1;
                E::Logico(p == "cierto")
            }
            Pieza::Signo("-") => {
                self.i += 1;
                E::Menos(Box::new(self.expresion(FUERZA_UNARIA)?))
            }
            Pieza::Signo("!") => {
                self.i += 1;
                E::No(Box::new(self.expresion(FUERZA_UNARIA)?))
            }
            Pieza::Signo("(") => {
                self.i += 1;
                let e = self.expresion(0)?;
                self.exige(")")?;
                return Ok(e);
            }
            Pieza::Palabra("si") => self.si()?,
            Pieza::Nombre(n) => {
                self.i += 1;
                if self.si_es(Pieza::Signo("(")) {
                    E::Llamada(n.to_string(), self.argumentos()?)
                } else {
                    E::Variable(n.to_string())
                }
            }
            _ => return Err(self.esperaba("una expresión")),
        };
        Ok(Nodo {
            es,
            zona: zona.start..self.hasta(),
        })
    }

    fn argumentos(&mut self) -> Res<Vec<Expresion>> {
        let mut args = Vec::new();
        while !self.si_es(Pieza::Signo(")")) {
            args.push(self.expresion(0)?);
            if !self.si_es(Pieza::Signo(",")) && self.mira() != Pieza::Signo(")") {
                return Err(self.esperaba("«,» o «)»"));
            }
        }
        Ok(args)
    }

    fn si(&mut self) -> Res<E> {
        self.i += 1;
        let condicion = Box::new(self.expresion(0)?);
        let entonces = self.bloque()?;
        let sino = if !self.si_es(Pieza::Palabra("sino")) {
            None
        } else if self.mira() == Pieza::Palabra("si") {
            // «sino si» es un bloque cuyo valor es otro «si».
            let inicio = self.zona().start;
            let otro = self.expresion(FUERZA_UNARIA)?;
            Some(Bloque {
                sentencias: Vec::new(),
                valor: Some(Box::new(otro)),
                zona: inicio..self.hasta(),
            })
        } else {
            Some(self.bloque()?)
        };
        Ok(E::Si(condicion, entonces, sino))
    }
}

enum Paso {
    Sentencia(Sentencia),
    Valor(Expresion),
}
