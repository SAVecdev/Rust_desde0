//! Hacer lo mismo con menos. Cada pasada es pequeña, y juntas se ayudan.
use crate::ri::{Fin, FuncionRi, Modulo, Paso, Valor};
use crate::sintaxis::Operador;
use std::collections::{HashMap, HashSet};

/// Lo que da una operación. `None` si es una división entre cero.
///
/// Es la **única** definición: la usan el optimizador y la máquina virtual.
pub fn calcular(op: Operador, a: i64, b: i64) -> Option<i64> {
    use Operador::*;
    Some(match op {
        Suma => a.wrapping_add(b),
        Resta => a.wrapping_sub(b),
        Por => a.wrapping_mul(b),
        Entre if b == 0 => return None,
        Resto if b == 0 => return None,
        Entre => a.wrapping_div(b),
        Resto => a.wrapping_rem(b),
        Igual => i64::from(a == b),
        Distinto => i64::from(a != b),
        Menor => i64::from(a < b),
        MenorIgual => i64::from(a <= b),
        Mayor => i64::from(a > b),
        MayorIgual => i64::from(a >= b),
        Y => a & b,
        O => a | b,
    })
}

pub fn optimizar(m: &mut Modulo) {
    for f in &mut m.funciones {
        // Una pasada descubre trabajo para otra: se repite hasta que nada cambie.
        loop {
            let antes = format!("{:?}", f.trozos);
            plegar(f);
            quitar_inalcanzables(f);
            coser(f);
            quitar_parametros_repetidos(f);
            quitar_repetidas(f);
            quitar_muertas(f);
            if format!("{:?}", f.trozos) == antes {
                break;
            }
        }
    }
}

/// Cambia cada valor por el que lo sustituye, en todo el código.
fn sustituir(f: &mut FuncionRi, cambios: &HashMap<Valor, Valor>) {
    if cambios.is_empty() {
        return;
    }
    let nuevo = |v: &mut Valor| {
        while let Some(n) = cambios.get(v) {
            *v = *n;
        }
    };
    for t in &mut f.trozos {
        for (_, p) in &mut t.pasos {
            match p {
                Paso::Constante(_) => {}
                Paso::Opera(_, a, b) => {
                    nuevo(a);
                    nuevo(b);
                }
                Paso::Llama(_, args) => args.iter_mut().for_each(nuevo),
                Paso::Escribe(a) => nuevo(a),
            }
        }
        if let Fin::Si(v, ..) | Fin::Devuelve(v) = &mut t.fin {
            nuevo(v);
        }
        for d in t.fin.destinos_mut() {
            d.args.iter_mut().for_each(nuevo);
        }
    }
}

fn constantes(f: &FuncionRi) -> HashMap<Valor, i64> {
    let pasos = f.trozos.iter().flat_map(|t| &t.pasos);
    pasos
        .filter_map(|(v, p)| match p {
            Paso::Constante(n) => Some((*v, *n)),
            _ => None,
        })
        .collect()
}

/// Calcula ahora lo que no depende de nada que se sepa más tarde.
fn plegar(f: &mut FuncionRi) {
    let mut sabidas = constantes(f);
    let mut cambios = HashMap::new();
    for t in &mut f.trozos {
        for (v, p) in &mut t.pasos {
            let Paso::Opera(op, a, b) = *p else { continue };
            let (ka, kb) = (sabidas.get(&a).copied(), sabidas.get(&b).copied());
            if let (Some(x), Some(y)) = (ka, kb)
                && let Some(n) = calcular(op, x, y)
            {
                *p = Paso::Constante(n);
                sabidas.insert(*v, n);
                continue;
            }
            use Operador::*;
            let igual_que = match (op, ka, kb) {
                (Suma, Some(0), _) | (Por, Some(1), _) => Some(b),
                (Suma | Resta, _, Some(0)) | (Por | Entre, _, Some(1)) => Some(a),
                _ => None,
            };
            if let Some(otro) = igual_que {
                cambios.insert(*v, otro);
                continue;
            }
            let fija = match op {
                Por if ka == Some(0) || kb == Some(0) => Some(0),
                Resta | Distinto | Menor | Mayor if a == b => Some(0),
                Igual | MenorIgual | MayorIgual if a == b => Some(1),
                _ => None,
            };
            if let Some(n) = fija {
                *p = Paso::Constante(n);
                sabidas.insert(*v, n);
            }
        }
        // Un «si» cuya condición ya se sabe es un salto normal.
        if let Fin::Si(c, a, b) = &t.fin
            && let Some(n) = sabidas.get(c)
        {
            t.fin = Fin::Ir(if *n != 0 { a.clone() } else { b.clone() });
        }
    }
    sustituir(f, &cambios);
}

/// Quita los trozos a los que nadie llega.
fn quitar_inalcanzables(f: &mut FuncionRi) {
    let mut vistos = HashSet::from([0]);
    let mut pendientes = vec![0];
    while let Some(i) = pendientes.pop() {
        for d in f.trozos[i].fin.destinos() {
            if vistos.insert(d.trozo) {
                pendientes.push(d.trozo);
            }
        }
    }
    let mut nuevos = HashMap::new();
    for i in 0..f.trozos.len() {
        if vistos.contains(&i) {
            nuevos.insert(i, nuevos.len());
        }
    }
    let mut i = 0;
    f.trozos.retain(|_| {
        i += 1;
        vistos.contains(&(i - 1))
    });
    for t in &mut f.trozos {
        for d in t.fin.destinos_mut() {
            d.trozo = nuevos[&d.trozo];
        }
    }
}

/// Si a un trozo solo se llega desde otro que siempre va a él, son uno.
fn coser(f: &mut FuncionRi) {
    let mut llegadas = vec![0; f.trozos.len()];
    llegadas[0] = 1; // a la entrada se llega desde fuera
    for d in f.trozos.iter().flat_map(|t| t.fin.destinos()) {
        llegadas[d.trozo] += 1;
    }
    let mut cambios = HashMap::new();
    for i in 0..f.trozos.len() {
        while let Fin::Ir(d) = &f.trozos[i].fin
            && llegadas[d.trozo] == 1
            && d.trozo != i
        {
            let (j, args) = (d.trozo, d.args.clone());
            let otro = &mut f.trozos[j];
            cambios.extend(otro.parametros.drain(..).zip(args));
            let pasos = std::mem::take(&mut otro.pasos);
            let fin = std::mem::replace(&mut otro.fin, Fin::Devuelve(Valor(0)));
            llegadas[j] = 0; // vacío: la próxima pasada lo borra
            f.trozos[i].pasos.extend(pasos);
            f.trozos[i].fin = fin;
        }
    }
    sustituir(f, &cambios);
    quitar_inalcanzables(f);
}

/// Un parámetro que recibe siempre lo mismo no hace falta.
fn quitar_parametros_repetidos(f: &mut FuncionRi) {
    let mut cambios = HashMap::new();
    for i in 1..f.trozos.len() {
        for (n, p) in f.trozos[i].parametros.iter().enumerate() {
            let destinos = f.trozos.iter().flat_map(|t| t.fin.destinos());
            let llegan = destinos.filter(|d| d.trozo == i).map(|d| d.args[n]);
            // Recibirse a sí mismo es seguir igual en otra vuelta del bucle.
            let mut otros: Vec<Valor> = llegan.filter(|v| v != p).collect();
            otros.dedup();
            if let [unico] = otros[..]
                && !cambios.values().any(|v| v == p)
                && !cambios.contains_key(&unico)
            {
                cambios.insert(*p, unico);
            }
        }
    }
    sustituir(f, &cambios);
}

/// Dentro de un trozo, no calcular dos veces lo mismo.
fn quitar_repetidas(f: &mut FuncionRi) {
    let mut cambios = HashMap::new();
    for t in &f.trozos {
        let mut hechas: HashMap<&Paso, Valor> = HashMap::new();
        for (v, p) in &t.pasos {
            if matches!(p, Paso::Constante(_) | Paso::Opera(..)) {
                match hechas.get(p) {
                    Some(otro) => {
                        cambios.insert(*v, *otro);
                    }
                    None => {
                        hechas.insert(p, *v);
                    }
                }
            }
        }
    }
    sustituir(f, &cambios);
}

/// Quita lo que calcula algo que nadie mira.
fn quitar_muertas(f: &mut FuncionRi) {
    let sabidas = constantes(f);
    // Un paso con efecto se queda aunque nadie use su resultado.
    let tiene_efecto = |p: &Paso| match p {
        Paso::Escribe(_) | Paso::Llama(..) => true,
        Paso::Opera(Operador::Entre | Operador::Resto, _, b) => {
            sabidas.get(b).is_none_or(|n| *n == 0) // dividir entre cero se nota
        }
        _ => false,
    };
    // De cada valor, de cuáles depende.
    let mut depende: HashMap<Valor, Vec<Valor>> = HashMap::new();
    let mut pendientes = Vec::new();
    for t in &f.trozos {
        for (v, p) in &t.pasos {
            let usa = match p {
                Paso::Constante(_) => vec![],
                Paso::Opera(_, a, b) => vec![*a, *b],
                Paso::Llama(_, args) => args.clone(),
                Paso::Escribe(a) => vec![*a],
            };
            if tiene_efecto(p) {
                pendientes.extend(&usa);
            }
            depende.insert(*v, usa);
        }
        if let Fin::Si(v, ..) | Fin::Devuelve(v) = &t.fin {
            pendientes.push(*v);
        }
        for d in t.fin.destinos() {
            for (p, a) in f.trozos[d.trozo].parametros.iter().zip(&d.args) {
                depende.entry(*p).or_default().push(*a);
            }
        }
    }
    let mut vivos = HashSet::new();
    while let Some(v) = pendientes.pop() {
        if vivos.insert(v) {
            pendientes.extend(depende.get(&v).into_iter().flatten());
        }
    }
    for t in &mut f.trozos {
        t.pasos
            .retain(|(v, p)| vivos.contains(v) || tiene_efecto(p));
    }
    for i in 1..f.trozos.len() {
        let queda: Vec<bool> = (f.trozos[i].parametros.iter())
            .map(|p| vivos.contains(p))
            .collect();
        let filtrar = |lista: &mut Vec<Valor>| {
            let mut q = queda.iter();
            lista.retain(|_| *q.next().unwrap_or(&true));
        };
        filtrar(&mut f.trozos[i].parametros);
        for t in &mut f.trozos {
            t.fin
                .destinos_mut()
                .filter(|d| d.trozo == i)
                .for_each(|d| filtrar(&mut d.args));
        }
    }
}
