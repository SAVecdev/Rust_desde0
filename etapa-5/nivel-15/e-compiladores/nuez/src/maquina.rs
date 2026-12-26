//! Una máquina virtual: instrucciones sencillas y un bucle que las ejecuta.
use crate::optimiza::calcular;
use crate::ri::{Destino, Fin, FuncionRi, Modulo, Paso, Valor, signo};
use crate::sintaxis::Operador;
use std::fmt;

type Registro = u32;

#[derive(Debug, Clone, PartialEq)]
pub enum Orden {
    Pon(Registro, i64),
    Copia(Registro, Registro),
    Opera(Operador, Registro, Registro, Registro),
    Llama(usize, Registro, Box<[Registro]>),
    Escribe(Registro),
    Salta(usize),
    /// Salta si el registro vale cero.
    SaltaSiNo(Registro, usize),
    Devuelve(Registro),
}

#[derive(Debug, Clone)]
pub struct Codigo {
    pub nombre: String,
    pub ordenes: Vec<Orden>,
    pub registros: usize,
}

#[derive(Debug, Clone)]
pub struct Programa {
    pub funciones: Vec<Codigo>,
    principal: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fallo {
    DivisionPorCero,
    PilaAgotada,
    SinCombustible,
}

impl fmt::Display for Fallo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::DivisionPorCero => "división por cero",
            Self::PilaAgotada => "demasiadas llamadas una dentro de otra",
            Self::SinCombustible => "se acabó el combustible",
        })
    }
}

/// Pone los trozos en fila y convierte los saltos en posiciones.
pub fn ensamblar(m: &Modulo) -> Programa {
    Programa {
        funciones: m.funciones.iter().map(codigo).collect(),
        principal: m.principal(),
    }
}

fn codigo(f: &FuncionRi) -> Codigo {
    let auxiliar = f.valores; // un registro de sobra para los intercambios
    let mut o = Vec::new();
    let mut inicios = Vec::new();
    for (i, t) in f.trozos.iter().enumerate() {
        inicios.push(o.len());
        for (Valor(v), p) in &t.pasos {
            o.push(match p {
                Paso::Constante(n) => Orden::Pon(*v, *n),
                Paso::Opera(op, a, b) => Orden::Opera(*op, *v, a.0, b.0),
                Paso::Llama(n, args) => Orden::Llama(*n, *v, args.iter().map(|a| a.0).collect()),
                Paso::Escribe(a) => Orden::Escribe(a.0),
            });
        }
        // De momento cada `Salta` guarda el número de trozo; luego se corrigen.
        let llegar = |o: &mut Vec<Orden>, d: &Destino| {
            let destinos = f.trozos[d.trozo].parametros.iter().map(|p| p.0);
            copiar_a_la_vez(
                o,
                destinos.zip(d.args.iter().map(|a| a.0)).collect(),
                auxiliar,
            );
        };
        match &t.fin {
            Fin::Ir(d) => {
                llegar(&mut o, d);
                if d.trozo != i + 1 {
                    o.push(Orden::Salta(d.trozo));
                }
            }
            Fin::Si(c, a, b) => {
                let salto = o.len();
                o.push(Orden::SaltaSiNo(c.0, 0));
                llegar(&mut o, a);
                o.push(Orden::Salta(a.trozo));
                // El camino falso puede necesitar copias: va aparte, justo aquí.
                o[salto] = Orden::SaltaSiNo(c.0, o.len());
                llegar(&mut o, b);
                o.push(Orden::Salta(b.trozo));
            }
            Fin::Devuelve(v) => o.push(Orden::Devuelve(v.0)),
        }
    }
    for orden in &mut o {
        if let Orden::Salta(t) = orden {
            *t = inicios[*t];
        }
    }
    Codigo {
        nombre: f.nombre.clone(),
        ordenes: o,
        registros: auxiliar as usize + 1,
    }
}

/// Copia varios registros como si todo ocurriera en el mismo instante.
fn copiar_a_la_vez(o: &mut Vec<Orden>, mut faltan: Vec<(Registro, Registro)>, auxiliar: Registro) {
    faltan.retain(|(a, de)| a != de);
    while !faltan.is_empty() {
        // Se puede copiar ya si nadie necesita el valor que se va a pisar.
        let libre = (faltan.iter()).position(|(a, _)| faltan.iter().all(|(_, de)| de != a));
        if let Some(i) = libre {
            let (a, de) = faltan.swap_remove(i);
            o.push(Orden::Copia(a, de));
        } else {
            // Todos se esperan en círculo: apartamos uno.
            let a = faltan[0].0;
            o.push(Orden::Copia(auxiliar, a));
            for (_, de) in faltan.iter_mut().filter(|(_, de)| *de == a) {
                *de = auxiliar;
            }
        }
    }
}

const LLAMADAS_MAXIMAS: usize = 100_000;

struct Llamada {
    funcion: usize,
    siguiente: usize,
    base: usize,
    /// En qué registro de quien llama se deja la respuesta.
    respuesta: Registro,
}

impl Programa {
    /// Ejecuta como mucho `combustible` órdenes y entrega lo escrito a `salida`.
    pub fn ejecutar(
        &self,
        mut combustible: u64,
        mut salida: impl FnMut(i64),
    ) -> Result<i64, Fallo> {
        let mut pila: Vec<Llamada> = Vec::new();
        let (mut funcion, mut pc, mut base) = (self.principal, 0, 0);
        let mut codigo = &self.funciones[funcion];
        let mut r = vec![0i64; codigo.registros];
        loop {
            combustible = combustible.checked_sub(1).ok_or(Fallo::SinCombustible)?;
            let orden = &codigo.ordenes[pc];
            pc += 1;
            let en = |x: &Registro| base + *x as usize;
            match orden {
                Orden::Pon(a, n) => r[en(a)] = *n,
                Orden::Copia(a, de) => r[en(a)] = r[en(de)],
                Orden::Opera(op, a, x, y) => {
                    r[en(a)] = calcular(*op, r[en(x)], r[en(y)]).ok_or(Fallo::DivisionPorCero)?;
                }
                Orden::Escribe(a) => salida(r[en(a)]),
                Orden::Salta(p) => pc = *p,
                Orden::SaltaSiNo(a, p) => {
                    if r[en(a)] == 0 {
                        pc = *p;
                    }
                }
                Orden::Llama(otra, respuesta, args) => {
                    if pila.len() == LLAMADAS_MAXIMAS {
                        return Err(Fallo::PilaAgotada);
                    }
                    pila.push(Llamada {
                        funcion,
                        siguiente: pc,
                        base,
                        respuesta: *respuesta,
                    });
                    // Los registros de la nueva van a continuación de los nuestros.
                    let nueva = base + codigo.registros;
                    codigo = &self.funciones[*otra];
                    r.resize(nueva + codigo.registros, 0);
                    for (i, a) in args.iter().enumerate() {
                        r[nueva + i] = r[en(a)];
                    }
                    (funcion, pc, base) = (*otra, 0, nueva);
                }
                Orden::Devuelve(a) => {
                    let v = r[en(a)];
                    let Some(l) = pila.pop() else { return Ok(v) };
                    r.truncate(base);
                    (funcion, pc, base) = (l.funcion, l.siguiente, l.base);
                    codigo = &self.funciones[funcion];
                    r[base + l.respuesta as usize] = v;
                }
            }
        }
    }
}

impl fmt::Display for Programa {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for c in &self.funciones {
            writeln!(f, "{} ({} registros)", c.nombre, c.registros)?;
            for (i, o) in c.ordenes.iter().enumerate() {
                write!(f, "  {i:>3}  ")?;
                match o {
                    Orden::Pon(a, n) => writeln!(f, "r{a} ← {n}")?,
                    Orden::Copia(a, de) => writeln!(f, "r{a} ← r{de}")?,
                    Orden::Opera(op, a, x, y) => writeln!(f, "r{a} ← r{x} {} r{y}", signo(*op))?,
                    Orden::Llama(n, a, args) => {
                        let args: Vec<_> = args.iter().map(|a| format!("r{a}")).collect();
                        writeln!(
                            f,
                            "r{a} ← {}({})",
                            self.funciones[*n].nombre,
                            args.join(", ")
                        )?;
                    }
                    Orden::Escribe(a) => writeln!(f, "escribe r{a}")?,
                    Orden::Salta(p) => writeln!(f, "salta a {p}")?,
                    Orden::SaltaSiNo(a, p) => writeln!(f, "si r{a} es 0, salta a {p}")?,
                    Orden::Devuelve(a) => writeln!(f, "devuelve r{a}")?,
                }
            }
        }
        Ok(())
    }
}
