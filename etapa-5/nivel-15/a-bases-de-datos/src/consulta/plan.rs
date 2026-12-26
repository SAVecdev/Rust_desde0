use super::{Catalogo, Condicion, Consulta, Operador, Tabla, Valor};
use std::fmt;

/// Un árbol de operaciones. Cada una pide filas a las de debajo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Plan {
    Recorrer {
        tabla: String,
    },
    PorIndice {
        tabla: String,
        columna: usize,
        valor: Valor,
    },
    Filtrar {
        origen: Box<Plan>,
        columna: usize,
        operador: Operador,
        valor: Valor,
    },
    /// Guarda `derecha` en un mapa y recorre `izquierda` preguntando.
    Unir {
        izquierda: Box<Plan>,
        derecha: Box<Plan>,
        columnas: (usize, usize),
    },
    Ordenar {
        origen: Box<Plan>,
        columna: usize,
        al_reves: bool,
    },
    Limitar {
        origen: Box<Plan>,
        cuantas: usize,
    },
    Elegir {
        origen: Box<Plan>,
        columnas: Vec<usize>,
    },
}

fn tabla<'a>(c: &'a Catalogo, nombre: &str) -> Result<&'a Tabla, String> {
    c.tablas
        .get(nombre)
        .ok_or_else(|| format!("no existe la tabla {nombre}"))
}

/// Cómo leer una tabla dadas las condiciones que solo hablan de ella.
fn acceso(
    c: &Catalogo,
    nombre: &str,
    mut condiciones: Vec<(usize, Condicion)>,
) -> Result<(Plan, usize), String> {
    let t = tabla(c, nombre)?;
    let mut filas = t.filas.len();
    let mut plan = Plan::Recorrer {
        tabla: nombre.to_string(),
    };
    // De los índices que sirven, el que deja menos filas.
    let mejor = condiciones
        .iter()
        .enumerate()
        .filter(|(_, (_, c))| c.operador == Operador::Igual)
        .filter_map(|(i, (columna, c))| {
            Some((t.indices.get(columna)?.get(&c.valor).map_or(0, Vec::len), i))
        })
        .min();
    if let Some((cuantas, i)) = mejor {
        let (columna, condicion) = condiciones.remove(i);
        plan = Plan::PorIndice {
            tabla: nombre.to_string(),
            columna,
            valor: condicion.valor,
        };
        filas = cuantas;
    }
    for (columna, c) in condiciones {
        filas = filas.div_ceil(if c.operador == Operador::Igual { 10 } else { 3 }); // estimación a ojo
        plan = Plan::Filtrar {
            origen: Box::new(plan),
            columna,
            operador: c.operador,
            valor: c.valor,
        };
    }
    Ok((plan, filas))
}

pub(super) fn planear(c: &Catalogo, consulta: &Consulta) -> Result<Plan, String> {
    let nombres = |n: &str| Ok::<_, String>(tabla(c, n)?.columnas.clone());
    let mut izquierda = consulta.tabla.clone();
    let mut columnas = nombres(&izquierda)?;
    let buscar = |columnas: &[String], n: &str| {
        let mut iguales = columnas
            .iter()
            .enumerate()
            .filter(|(_, c)| *c == n)
            .map(|(i, _)| i);
        match (iguales.next(), iguales.next()) {
            (Some(i), None) => Ok(i),
            (Some(_), Some(_)) => Err(format!("la columna {n} está en las dos tablas")),
            (None, _) => Err(format!("no existe la columna {n}")),
        }
    };
    // Cada condición baja hasta la tabla a la que pertenece.
    let suyas = |columnas: &[String]| -> Vec<(usize, Condicion)> {
        consulta
            .condiciones
            .iter()
            .filter_map(|c| Some((columnas.iter().position(|x| *x == c.columna)?, c.clone())))
            .collect()
    };
    let mut plan = match &consulta.union {
        None => acceso(c, &izquierda, suyas(&columnas))?.0,
        Some((otra, a, b)) => {
            let mut derecha = otra.clone();
            let mut de_la_otra = nombres(&derecha)?;
            let (mut p1, mut n1) = acceso(c, &izquierda, suyas(&columnas))?;
            let (mut p2, mut n2) = acceso(c, &derecha, suyas(&de_la_otra))?;
            if n1 < n2 {
                // En el mapa va siempre la que deje menos filas.
                (p1, p2) = (p2, p1);
                (n1, n2) = (n2, n1);
                (izquierda, derecha) = (derecha, izquierda);
                std::mem::swap(&mut columnas, &mut de_la_otra);
            }
            debug_assert!(n1 >= n2 && izquierda != derecha);
            let (a, b) = if columnas.contains(a) { (a, b) } else { (b, a) };
            let claves = (buscar(&columnas, a)?, buscar(&de_la_otra, b)?);
            columnas.append(&mut de_la_otra);
            Plan::Unir {
                izquierda: Box::new(p1),
                derecha: Box::new(p2),
                columnas: claves,
            }
        }
    };
    for condicion in &consulta.condiciones {
        buscar(&columnas, &condicion.columna)?;
    }
    if let Some((columna, al_reves)) = &consulta.orden {
        plan = Plan::Ordenar {
            origen: Box::new(plan),
            columna: buscar(&columnas, columna)?,
            al_reves: *al_reves,
        };
    }
    if let Some(cuantas) = consulta.limite {
        plan = Plan::Limitar {
            origen: Box::new(plan),
            cuantas,
        };
    }
    if !consulta.columnas.is_empty() {
        let elegidas = consulta
            .columnas
            .iter()
            .map(|n| buscar(&columnas, n))
            .collect::<Result<_, _>>()?;
        plan = Plan::Elegir {
            origen: Box::new(plan),
            columnas: elegidas,
        };
    }
    Ok(plan)
}

impl fmt::Display for Plan {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fn rama(p: &Plan, nivel: usize, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            let margen = "  ".repeat(nivel);
            let debajo: Vec<&Plan> = match p {
                Plan::Recorrer { tabla } => {
                    writeln!(f, "{margen}Recorrer {tabla} entera")?;
                    vec![]
                }
                Plan::PorIndice {
                    tabla,
                    columna,
                    valor,
                } => {
                    writeln!(f, "{margen}Índice de {tabla}, columna {columna} = {valor}")?;
                    vec![]
                }
                Plan::Filtrar {
                    origen,
                    columna,
                    operador,
                    valor,
                } => {
                    writeln!(f, "{margen}Filtrar columna {columna} {operador:?} {valor}")?;
                    vec![origen]
                }
                Plan::Unir {
                    izquierda,
                    derecha,
                    columnas,
                } => {
                    writeln!(f, "{margen}Unir por {} y {}", columnas.0, columnas.1)?;
                    vec![izquierda, derecha]
                }
                Plan::Ordenar {
                    origen,
                    columna,
                    al_reves,
                } => {
                    writeln!(
                        f,
                        "{margen}Ordenar por {columna}{}",
                        if *al_reves { ", al revés" } else { "" }
                    )?;
                    vec![origen]
                }
                Plan::Limitar { origen, cuantas } => {
                    writeln!(f, "{margen}Limitar a {cuantas}")?;
                    vec![origen]
                }
                Plan::Elegir { origen, columnas } => {
                    writeln!(f, "{margen}Elegir columnas {columnas:?}")?;
                    vec![origen]
                }
            };
            debajo.into_iter().try_for_each(|p| rama(p, nivel + 1, f))
        }
        rama(self, 0, f)
    }
}
