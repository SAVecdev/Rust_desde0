use super::{Catalogo, Fila, Operador, Plan, Valor};
use std::collections::HashMap;

type Filas<'a> = Box<dyn Iterator<Item = Fila> + 'a>;

pub(super) fn ejecutar<'a>(c: &'a Catalogo, plan: &Plan) -> Filas<'a> {
    match plan.clone() {
        Plan::Recorrer { tabla } => Box::new(c.tablas[&tabla].filas.iter().cloned()),
        Plan::PorIndice {
            tabla,
            columna,
            valor,
        } => {
            let t = &c.tablas[&tabla];
            let posiciones = t.indices[&columna]
                .get(&valor)
                .map_or(&[][..], Vec::as_slice);
            Box::new(posiciones.iter().map(|&i| t.filas[i].clone()))
        }
        Plan::Filtrar {
            origen,
            columna,
            operador,
            valor,
        } => Box::new(ejecutar(c, &origen).filter(move |f| match operador {
            Operador::Igual => f[columna] == valor,
            Operador::Menor => f[columna] < valor,
            Operador::Mayor => f[columna] > valor,
        })),
        Plan::Unir {
            izquierda,
            derecha,
            columnas: (a, b),
        } => {
            let mut mapa: HashMap<Valor, Vec<Fila>> = HashMap::new();
            for fila in ejecutar(c, &derecha) {
                mapa.entry(fila[b].clone()).or_default().push(fila);
            }
            Box::new(ejecutar(c, &izquierda).flat_map(move |fila| {
                let parejas = mapa.get(&fila[a]).map_or(&[][..], Vec::as_slice);
                parejas
                    .iter()
                    .map(|otra| [&fila[..], otra].concat())
                    .collect::<Vec<_>>()
            }))
        }
        Plan::Ordenar {
            origen,
            columna,
            al_reves,
        } => {
            let mut filas: Vec<Fila> = ejecutar(c, &origen).collect();
            filas.sort_by(|x, y| x[columna].cmp(&y[columna]));
            if al_reves {
                filas.reverse();
            }
            Box::new(filas.into_iter())
        }
        Plan::Limitar { origen, cuantas } => Box::new(ejecutar(c, &origen).take(cuantas)),
        Plan::Elegir { origen, columnas } => Box::new(
            ejecutar(c, &origen).map(move |f| columnas.iter().map(|&i| f[i].clone()).collect()),
        ),
    }
}
