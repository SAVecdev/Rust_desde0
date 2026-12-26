//! La representación intermedia: bloques de pasos sencillos en los que cada
//! valor se define **una sola vez** (forma SSA).
use crate::sintaxis::{Bloque, E, Expresion, Funcion, Operador, S, Sentencia};
use crate::tipos::Firmas;
use std::collections::HashMap;
use std::fmt;

/// El resultado de un paso. Se define una vez y no cambia nunca.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Valor(pub u32);

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Paso {
    Constante(i64),
    Opera(Operador, Valor, Valor),
    /// Llama a la función número tal.
    Llama(usize, Vec<Valor>),
    Escribe(Valor),
}

/// A dónde se salta, y con qué valores para sus parámetros.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Destino {
    pub trozo: usize,
    pub args: Vec<Valor>,
}

/// Lo último que hace un trozo. Siempre hay uno, y solo uno.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Fin {
    Ir(Destino),
    Si(Valor, Destino, Destino),
    Devuelve(Valor),
}

/// Pasos que se ejecutan de corrido: se entra por arriba y se sale por abajo.
#[derive(Debug, Clone)]
pub struct Trozo {
    pub parametros: Vec<Valor>,
    pub pasos: Vec<(Valor, Paso)>,
    pub fin: Fin,
}

#[derive(Debug, Clone)]
pub struct FuncionRi {
    pub nombre: String,
    /// El primero es la entrada, y sus parámetros son los de la función.
    pub trozos: Vec<Trozo>,
    /// Cuántos valores se han repartido.
    pub valores: u32,
}

#[derive(Debug, Clone)]
pub struct Modulo {
    pub funciones: Vec<FuncionRi>,
}

impl Modulo {
    pub fn principal(&self) -> usize {
        let i = self.funciones.iter().position(|f| f.nombre == "principal");
        i.expect("el comprobador exige que exista")
    }

    pub fn pasos(&self) -> usize {
        let trozos = self.funciones.iter().flat_map(|f| &f.trozos);
        trozos.map(|t| t.pasos.len() + 1).sum()
    }
}

impl Fin {
    pub fn destinos(&self) -> impl Iterator<Item = &Destino> {
        let (a, b) = match self {
            Self::Ir(d) => (Some(d), None),
            Self::Si(_, a, b) => (Some(a), Some(b)),
            Self::Devuelve(_) => (None, None),
        };
        a.into_iter().chain(b)
    }

    pub fn destinos_mut(&mut self) -> impl Iterator<Item = &mut Destino> {
        let (a, b) = match self {
            Self::Ir(d) => (Some(d), None),
            Self::Si(_, a, b) => (Some(a), Some(b)),
            Self::Devuelve(_) => (None, None),
        };
        a.into_iter().chain(b)
    }
}

/// Construye la representación a partir de un programa **ya comprobado**.
pub fn bajar(programa: &[Funcion], _: &Firmas) -> Modulo {
    let numeros: HashMap<&str, usize> = (programa.iter().enumerate())
        .map(|(i, f)| (f.nombre.es.as_str(), i))
        .collect();
    let funciones = programa
        .iter()
        .map(|f| Obra::funcion(f, &numeros))
        .collect();
    Modulo { funciones }
}

struct Obra<'p> {
    numeros: &'p HashMap<&'p str, usize>,
    trozos: Vec<Trozo>,
    /// El trozo en el que se está escribiendo.
    actual: usize,
    valores: u32,
    /// Qué valor tiene **ahora** cada variable a la vista.
    variables: Vec<(&'p str, Valor)>,
}

impl<'p> Obra<'p> {
    fn funcion(f: &'p Funcion, numeros: &'p HashMap<&'p str, usize>) -> FuncionRi {
        let mut o = Obra {
            numeros,
            trozos: Vec::new(),
            actual: 0,
            valores: 0,
            variables: Vec::new(),
        };
        o.actual = o.trozo(f.parametros.len());
        for ((p, _), v) in f.parametros.iter().zip(o.trozos[0].parametros.clone()) {
            o.variables.push((&p.es, v));
        }
        let v = o.bloque(&f.cuerpo);
        o.terminar(Fin::Devuelve(v));
        FuncionRi {
            nombre: f.nombre.es.clone(),
            trozos: o.trozos,
            valores: o.valores,
        }
    }

    fn valor(&mut self) -> Valor {
        self.valores += 1;
        Valor(self.valores - 1)
    }

    fn trozo(&mut self, parametros: usize) -> usize {
        let parametros: Vec<Valor> = (0..parametros).map(|_| self.valor()).collect();
        self.trozos.push(Trozo {
            parametros,
            pasos: Vec::new(),
            fin: Fin::Devuelve(Valor(0)), // provisional: `terminar` lo cambia
        });
        self.trozos.len() - 1
    }

    fn paso(&mut self, p: Paso) -> Valor {
        let v = self.valor();
        self.trozos[self.actual].pasos.push((v, p));
        v
    }

    fn terminar(&mut self, fin: Fin) {
        self.trozos[self.actual].fin = fin;
    }

    fn ir(&mut self, trozo: usize, args: Vec<Valor>) {
        self.terminar(Fin::Ir(Destino { trozo, args }));
    }

    fn valores_ahora(&self) -> Vec<Valor> {
        self.variables.iter().map(|(_, v)| *v).collect()
    }

    /// Las variables pasan a valer los parámetros de este trozo.
    fn adoptar(&mut self, trozo: usize) {
        for ((_, v), p) in self
            .variables
            .iter_mut()
            .zip(&self.trozos[trozo].parametros)
        {
            *v = *p;
        }
    }

    fn bloque(&mut self, b: &'p Bloque) -> Valor {
        let antes = self.variables.len();
        for s in &b.sentencias {
            self.sentencia(s);
        }
        let v = match &b.valor {
            Some(e) => self.expresion(e),
            None => self.paso(Paso::Constante(0)), // «nada», que nadie usará
        };
        self.variables.truncate(antes);
        v
    }

    fn sentencia(&mut self, s: &'p Sentencia) {
        match &s.es {
            S::Sea(n, _, e) => {
                let v = self.expresion(e);
                self.variables.push((n, v));
            }
            S::Cambiar(n, e) => {
                let v = self.expresion(e);
                // No se cambia ningún valor: el nombre pasa a señalar otro.
                if let Some(x) = self.variables.iter_mut().rev().find(|(m, _)| m == n) {
                    x.1 = v;
                }
            }
            S::Escribe(e) => {
                let v = self.expresion(e);
                self.paso(Paso::Escribe(v));
            }
            S::Devuelve(e) => {
                let v = match e {
                    Some(e) => self.expresion(e),
                    None => self.paso(Paso::Constante(0)),
                };
                self.terminar(Fin::Devuelve(v));
                self.actual = self.trozo(0); // lo que siga no lo alcanza nadie
            }
            S::Suelta(e) => {
                self.expresion(e);
            }
            S::Mientras(c, cuerpo) => {
                // La cabecera se alcanza desde fuera y desde el final del cuerpo:
                // cada variable entra como parámetro, porque viene de dos sitios.
                let n = self.variables.len();
                let cabecera = self.trozo(n);
                self.ir(cabecera, self.valores_ahora());
                self.actual = cabecera;
                self.adoptar(cabecera);
                let en_cabecera = self.variables.clone();

                let c = self.expresion(c);
                let (dentro, fuera) = (self.trozo(0), self.trozo(0));
                let al_salir = self.variables.clone();
                self.terminar(Fin::Si(c, sin_args(dentro), sin_args(fuera)));

                self.actual = dentro;
                self.bloque(cuerpo);
                self.ir(cabecera, self.valores_ahora());
                debug_assert_eq!(en_cabecera.len(), self.variables.len());

                self.actual = fuera;
                self.variables = al_salir;
            }
        }
    }

    fn expresion(&mut self, e: &'p Expresion) -> Valor {
        match &e.es {
            E::Numero(n) => self.paso(Paso::Constante(*n)),
            E::Logico(b) => self.paso(Paso::Constante(i64::from(*b))),
            E::Variable(n) => {
                let x = self.variables.iter().rev().find(|(m, _)| m == n);
                x.expect("el comprobador garantiza que existe").1
            }
            E::Menos(a) => {
                let cero = self.paso(Paso::Constante(0));
                let a = self.expresion(a);
                self.paso(Paso::Opera(Operador::Resta, cero, a))
            }
            E::No(a) => {
                let a = self.expresion(a);
                let cero = self.paso(Paso::Constante(0));
                self.paso(Paso::Opera(Operador::Igual, a, cero))
            }
            // `a && b` es «si a { b } sino { falso }»: puede que b no se ejecute.
            E::Binaria(Operador::Y, a, b) => {
                let a = self.expresion(a);
                self.elegir(a, |o| o.expresion(b), |o| o.paso(Paso::Constante(0)))
            }
            E::Binaria(Operador::O, a, b) => {
                let a = self.expresion(a);
                self.elegir(a, |o| o.paso(Paso::Constante(1)), |o| o.expresion(b))
            }
            E::Binaria(op, a, b) => {
                let (a, b) = (self.expresion(a), self.expresion(b));
                self.paso(Paso::Opera(*op, a, b))
            }
            E::Llamada(n, args) => {
                let args = args.iter().map(|a| self.expresion(a)).collect();
                self.paso(Paso::Llama(self.numeros[n.as_str()], args))
            }
            E::Si(c, a, b) => {
                let c = self.expresion(c);
                self.elegir(
                    c,
                    |o| o.bloque(a),
                    |o| match b {
                        Some(b) => o.bloque(b),
                        None => o.paso(Paso::Constante(0)),
                    },
                )
            }
        }
    }

    /// Dos caminos que se separan y se vuelven a juntar.
    fn elegir(
        &mut self,
        c: Valor,
        cierto: impl FnOnce(&mut Self) -> Valor,
        falso: impl FnOnce(&mut Self) -> Valor,
    ) -> Valor {
        let (a, b) = (self.trozo(0), self.trozo(0));
        self.terminar(Fin::Si(c, sin_args(a), sin_args(b)));
        let antes = self.variables.clone();
        // El encuentro recibe todas las variables y, al final, el resultado.
        let encuentro = self.trozo(antes.len() + 1);

        self.actual = a;
        let v = cierto(self);
        let mut args = self.valores_ahora();
        args.push(v);
        self.ir(encuentro, args);

        self.actual = b;
        self.variables = antes;
        let v = falso(self);
        let mut args = self.valores_ahora();
        args.push(v);
        self.ir(encuentro, args);

        self.actual = encuentro;
        self.adoptar(encuentro);
        self.trozos[encuentro].parametros[self.variables.len()]
    }
}

fn sin_args(trozo: usize) -> Destino {
    Destino {
        trozo,
        args: Vec::new(),
    }
}

// ---------- Para leerla ----------

impl fmt::Display for Valor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "v{}", self.0)
    }
}

struct Lista<'a>(&'a [Valor]);
impl fmt::Display for Lista<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("(")?;
        for (i, v) in self.0.iter().enumerate() {
            write!(f, "{}{v}", if i > 0 { ", " } else { "" })?;
        }
        f.write_str(")")
    }
}

impl fmt::Display for Destino {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "t{}{}", self.trozo, Lista(&self.args))
    }
}

pub fn signo(op: Operador) -> &'static str {
    use Operador::*;
    match op {
        Suma => "+",
        Resta => "-",
        Por => "*",
        Entre => "/",
        Resto => "%",
        Igual => "==",
        Distinto => "!=",
        Menor => "<",
        MenorIgual => "<=",
        Mayor => ">",
        MayorIgual => ">=",
        Y => "&&",
        O => "||",
    }
}

impl fmt::Display for Modulo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for fun in &self.funciones {
            writeln!(f, "fun {}", fun.nombre)?;
            for (i, t) in fun.trozos.iter().enumerate() {
                writeln!(f, "  t{i}{}:", Lista(&t.parametros))?;
                for (v, p) in &t.pasos {
                    match p {
                        Paso::Constante(n) => writeln!(f, "    {v} = {n}")?,
                        Paso::Opera(op, a, b) => writeln!(f, "    {v} = {a} {} {b}", signo(*op))?,
                        Paso::Llama(n, args) => {
                            let nombre = &self.funciones[*n].nombre;
                            writeln!(f, "    {v} = {nombre}{}", Lista(args))?;
                        }
                        Paso::Escribe(a) => writeln!(f, "    escribe {a}")?,
                    }
                }
                match &t.fin {
                    Fin::Ir(d) => writeln!(f, "    ir a {d}")?,
                    Fin::Si(c, a, b) => writeln!(f, "    si {c} ir a {a}, sino a {b}")?,
                    Fin::Devuelve(v) => writeln!(f, "    devuelve {v}")?,
                }
            }
        }
        Ok(())
    }
}
