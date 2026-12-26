//! Nombres y tipos: qué es cada cosa antes de ejecutar nada.
use crate::error::{Error, Zona};
use crate::sintaxis::{Bloque, E, Expresion, Funcion, Operador, S, Sentencia, Tipo};
use std::collections::HashMap;

/// Un tipo que quizá todavía no conocemos.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum T {
    Sabido(Tipo),
    /// La incógnita número tal.
    Incognita(usize),
}
const ENTERO: T = T::Sabido(Tipo::Entero);
const LOGICO: T = T::Sabido(Tipo::Logico);
const NADA: T = T::Sabido(Tipo::Nada);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Firma {
    pub parametros: Vec<Tipo>,
    pub devuelve: Tipo,
}

const DEVUELVE: &str = "lo que devuelve";

/// Lo que se ha averiguado de cada función.
pub type Firmas = HashMap<String, Firma>;

struct Declarada {
    parametros: Vec<T>,
    devuelve: T,
    zona: Zona,
}

struct Comprobador<'p> {
    funciones: HashMap<&'p str, Declarada>,
    /// Qué sabemos de cada incógnita.
    respuestas: Vec<Option<T>>,
    /// Un cajón de nombres por cada bloque abierto. El último es el de dentro.
    ambitos: Vec<HashMap<&'p str, (T, Zona)>>,
    /// Lo que devuelve la función que se está comprobando.
    devuelve: T,
    errores: Vec<Error>,
}

pub fn comprobar(programa: &[Funcion]) -> Result<Firmas, Vec<Error>> {
    let mut c = Comprobador {
        funciones: HashMap::new(),
        respuestas: Vec::new(),
        ambitos: Vec::new(),
        devuelve: NADA,
        errores: Vec::new(),
    };
    // Primera vuelta: los nombres. Así una función puede llamar a otra posterior.
    for f in programa {
        let declarada = Declarada {
            parametros: f
                .parametros
                .iter()
                .map(|(_, t)| c.o_incognita(*t))
                .collect(),
            devuelve: c.o_incognita(f.devuelve),
            zona: f.nombre.zona.clone(),
        };
        if let Some(otra) = c.funciones.insert(&f.nombre.es, declarada) {
            let e = Error::new(
                format!("ya hay una función «{}»", f.nombre.es),
                f.nombre.zona.clone(),
            );
            c.errores
                .push(e.con_nota("la primera está aquí", otra.zona));
        }
    }
    // Segunda vuelta: los cuerpos.
    for f in programa {
        c.funcion(f);
    }
    match c.funciones.get("principal") {
        None => c
            .errores
            .push(Error::new("falta la función «principal»", 0..0)),
        Some(p) if !p.parametros.is_empty() => {
            let zona = p.zona.clone();
            c.errores
                .push(Error::new("«principal» no recibe nada", zona));
        }
        Some(_) => {}
    }
    let mut firmas = Firmas::new();
    for f in programa {
        firmas.insert(f.nombre.es.clone(), c.firma(f));
    }
    if c.errores.is_empty() {
        Ok(firmas)
    } else {
        c.errores.sort_by_key(|e| e.zona.start);
        Err(c.errores)
    }
}

fn nombre(t: T) -> &'static str {
    match t {
        ENTERO => "Entero",
        LOGICO => "Logico",
        NADA => "Nada",
        T::Incognita(_) => "algo por deducir",
    }
}

impl<'p> Comprobador<'p> {
    fn incognita(&mut self) -> T {
        self.respuestas.push(None);
        T::Incognita(self.respuestas.len() - 1)
    }

    fn o_incognita(&mut self, tipo: Option<Tipo>) -> T {
        tipo.map_or_else(|| self.incognita(), T::Sabido)
    }

    /// Sigue las respuestas hasta el final.
    fn resolver(&self, mut t: T) -> T {
        while let T::Incognita(i) = t
            && let Some(mas) = self.respuestas[i]
        {
            t = mas;
        }
        t
    }

    /// Declara que dos tipos son el mismo. Devuelve `false` si es imposible.
    fn unir(&mut self, a: T, b: T) -> bool {
        match (self.resolver(a), self.resolver(b)) {
            (a, b) if a == b => true,
            (T::Incognita(i), otro) | (otro, T::Incognita(i)) => {
                self.respuestas[i] = Some(otro);
                true
            }
            _ => false,
        }
    }

    fn exigir(&mut self, esperado: T, hallado: T, zona: &Zona) {
        if !self.unir(esperado, hallado) {
            let (e, h) = (
                nombre(self.resolver(esperado)),
                nombre(self.resolver(hallado)),
            );
            let mensaje = format!("esperaba {e} y es {h}");
            self.errores.push(Error::new(mensaje, zona.clone()));
        }
    }

    fn funcion(&mut self, f: &'p Funcion) {
        let d = &self.funciones[f.nombre.es.as_str()];
        self.devuelve = d.devuelve;
        let tipos = d.parametros.clone();
        let mut cajon = HashMap::new();
        for ((p, _), t) in f.parametros.iter().zip(tipos) {
            if cajon.insert(p.es.as_str(), (t, p.zona.clone())).is_some() {
                let mensaje = format!("«{}» está repetido", p.es);
                self.errores.push(Error::new(mensaje, p.zona.clone()));
            }
        }
        self.ambitos = vec![cajon];
        let t = self.bloque(&f.cuerpo);
        // Si el cuerpo termina con «devuelve», ya se comprobó allí.
        if !termina(&f.cuerpo) {
            let zona = f.cuerpo.valor.as_ref().map_or(&f.nombre.zona, |v| &v.zona);
            self.exigir(self.devuelve, t, zona);
        }
    }

    fn firma(&mut self, f: &Funcion) -> Firma {
        let d = &self.funciones[f.nombre.es.as_str()];
        let (tipos, devuelve) = (d.parametros.clone(), d.devuelve);
        let mut cerrar = |t: T, que: &str, zona: &Zona| match self.resolver(t) {
            T::Sabido(Tipo::Nada) if que != DEVUELVE => {
                self.errores
                    .push(Error::new(format!("{que} no puede ser Nada"), zona.clone()));
                Tipo::Nada
            }
            T::Sabido(t) => t,
            T::Incognita(_) => {
                let e = Error::new(
                    format!("no puedo deducir el tipo de {que}: escríbelo"),
                    zona.clone(),
                );
                self.errores.push(e);
                Tipo::Nada
            }
        };
        Firma {
            parametros: (f.parametros.iter().zip(tipos))
                .map(|((p, _), t)| cerrar(t, &format!("«{}»", p.es), &p.zona))
                .collect(),
            devuelve: cerrar(devuelve, DEVUELVE, &f.nombre.zona),
        }
    }

    fn bloque(&mut self, b: &'p Bloque) -> T {
        self.ambitos.push(HashMap::new());
        for s in &b.sentencias {
            self.sentencia(s);
        }
        let t = b.valor.as_ref().map_or(NADA, |v| self.expresion(v));
        self.ambitos.pop();
        t
    }

    fn sentencia(&mut self, s: &'p Sentencia) {
        match &s.es {
            S::Sea(n, tipo, e) => {
                // La expresión se mira antes: `sea x = x + 1;` usa la `x` de fuera.
                let hallado = self.expresion(e);
                let t = tipo.map_or(hallado, T::Sabido);
                self.exigir(t, hallado, &e.zona);
                if self.resolver(t) == NADA {
                    self.errores
                        .push(Error::new("esto no produce ningún valor", e.zona.clone()));
                }
                if let Some(cajon) = self.ambitos.last_mut() {
                    cajon.insert(n, (t, s.zona.clone()));
                }
            }
            S::Cambiar(n, e) => {
                let hallado = self.expresion(e);
                let t = self.variable(n, &s.zona);
                self.exigir(t, hallado, &e.zona);
            }
            S::Mientras(c, cuerpo) => {
                let t = self.expresion(c);
                self.exigir(LOGICO, t, &c.zona);
                let t = self.bloque(cuerpo);
                let zona = cuerpo.valor.as_ref().map_or(&cuerpo.zona, |v| &v.zona);
                self.exigir(NADA, t, zona);
            }
            S::Escribe(e) => {
                let t = self.expresion(e);
                self.exigir(ENTERO, t, &e.zona);
            }
            S::Devuelve(e) => {
                let t = e.as_ref().map_or(NADA, |e| self.expresion(e));
                self.exigir(self.devuelve, t, &s.zona);
            }
            S::Suelta(e) => {
                self.expresion(e);
            }
        }
    }

    fn variable(&mut self, n: &str, zona: &Zona) -> T {
        // Del bloque de dentro hacia fuera: gana la más cercana.
        if let Some((t, _)) = self.ambitos.iter().rev().find_map(|a| a.get(n)) {
            return *t;
        }
        let mut e = Error::new(format!("no existe «{n}»"), zona.clone());
        let conocidas = self.ambitos.iter().flatten();
        if let Some((parecida, (_, z))) = conocidas
            .filter(|(c, _)| parecidas(c, n))
            .min_by_key(|(c, _)| **c)
        {
            e = e.con_nota(format!("¿querías decir «{parecida}»?"), z.clone());
        }
        self.errores.push(e);
        self.incognita() // para que un nombre mal escrito no provoque diez errores más
    }

    fn expresion(&mut self, e: &'p Expresion) -> T {
        match &e.es {
            E::Numero(_) => ENTERO,
            E::Logico(_) => LOGICO,
            E::Variable(n) => self.variable(n, &e.zona),
            E::Menos(a) => {
                let t = self.expresion(a);
                self.exigir(ENTERO, t, &a.zona);
                ENTERO
            }
            E::No(a) => {
                let t = self.expresion(a);
                self.exigir(LOGICO, t, &a.zona);
                LOGICO
            }
            E::Binaria(op, a, b) => {
                use Operador::*;
                let (ta, tb) = (self.expresion(a), self.expresion(b));
                let (pide, da) = match op {
                    Suma | Resta | Por | Entre | Resto => (ENTERO, ENTERO),
                    Menor | MenorIgual | Mayor | MayorIgual => (ENTERO, LOGICO),
                    Y | O => (LOGICO, LOGICO),
                    Igual | Distinto => (ta, LOGICO), // cualquiera, pero los dos iguales
                };
                self.exigir(pide, ta, &a.zona);
                self.exigir(pide, tb, &b.zona);
                da
            }
            E::Llamada(n, args) => {
                let tipos: Vec<T> = args.iter().map(|a| self.expresion(a)).collect();
                let Some(d) = self.funciones.get(n.as_str()) else {
                    let e = Error::new(format!("no existe la función «{n}»"), e.zona.clone());
                    self.errores.push(e);
                    return self.incognita();
                };
                let (parametros, devuelve, zona) =
                    (d.parametros.clone(), d.devuelve, d.zona.clone());
                if parametros.len() != args.len() {
                    let mensaje =
                        format!("«{n}» recibe {} y le das {}", parametros.len(), args.len());
                    let e = Error::new(mensaje, e.zona.clone());
                    self.errores.push(e.con_nota("se declara aquí", zona));
                }
                for ((p, t), a) in parametros.into_iter().zip(tipos).zip(args) {
                    self.exigir(p, t, &a.zona);
                }
                devuelve
            }
            E::Si(c, entonces, sino) => {
                let t = self.expresion(c);
                self.exigir(LOGICO, t, &c.zona);
                let a = self.bloque(entonces);
                let Some(sino) = sino else {
                    if !termina(entonces) {
                        let zona = entonces.valor.as_ref().map_or(&entonces.zona, |v| &v.zona);
                        self.exigir(NADA, a, zona); // sin «sino» no hay valor que dar
                    }
                    return NADA;
                };
                let b = self.bloque(sino);
                match (termina(entonces), termina(sino)) {
                    (true, _) => b,
                    (_, true) => a,
                    _ => {
                        let zona = sino.valor.as_ref().map_or(&sino.zona, |v| &v.zona);
                        self.exigir(a, b, zona);
                        a
                    }
                }
            }
        }
    }
}

/// `true` si después de este bloque no se sigue, porque siempre devuelve antes.
pub fn termina(b: &Bloque) -> bool {
    let en_si = |e: &Expresion| matches!(&e.es, E::Si(_, a, Some(b)) if termina(a) && termina(b));
    b.sentencias.iter().any(|s| match &s.es {
        S::Devuelve(_) => true,
        S::Suelta(e) => en_si(e),
        _ => false,
    }) || b.valor.as_deref().is_some_and(en_si)
}

/// Dos nombres que se distinguen en una sola letra.
fn parecidas(a: &str, b: &str) -> bool {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    let iguales = a.iter().zip(&b).take_while(|(x, y)| x == y).count();
    let (ra, rb) = (&a[iguales..], &b[iguales..]);
    let sin = |r: &[char]| r.get(1..).unwrap_or(&[]).to_vec();
    a != b && a.len() > 2 && (sin(ra) == *rb || *ra == sin(rb) || sin(ra) == sin(rb))
}
