//! De cientos de miles de viajes sueltos a una fila por estación y hora.
use explora::ESTACIONES;
use polars::prelude::*;
use std::collections::HashMap;
use std::path::Path;

/// Lo que se sabía antes de que ocurriera, y lo que ocurrió.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hora {
    pub estacion: usize,
    pub dia: u32,
    pub hora: u32,
    pub grados: f64,
    pub lluvia: f64,
    pub viajes: f64,
}

pub fn horas(ruta: &Path) -> PolarsResult<Vec<Hora>> {
    let tabla =
        LazyFrame::scan_parquet(ruta.to_string_lossy().as_ref().into(), Default::default())?
            .group_by([col("dia"), col("hora"), col("estacion")])
            .agg([
                len().alias("viajes"),
                col("grados").first(),
                col("lluvia").first(),
            ])
            .collect()?;
    let entero = |c: &str| tabla.column(c)?.cast(&DataType::UInt32);
    let (dia, hora, viajes) = (entero("dia")?, entero("hora")?, entero("viajes")?);
    let (dia, hora, viajes) = (dia.u32()?, hora.u32()?, viajes.u32()?);
    let (grados, lluvia) = (
        tabla.column("grados")?.f64()?,
        tabla.column("lluvia")?.f64()?,
    );
    let estacion = tabla.column("estacion")?.str()?;

    let mut cuantos = HashMap::new();
    let mut clima = HashMap::new();
    for i in 0..tabla.height() {
        let (Some(d), Some(h), Some(v)) = (dia.get(i), hora.get(i), viajes.get(i)) else {
            continue;
        };
        let nombre = estacion.get(i).unwrap_or("");
        let Some(e) = ESTACIONES.iter().position(|(n, _)| *n == nombre) else {
            continue;
        };
        cuantos.insert((d, h, e), f64::from(v));
        if let (Some(g), Some(ll)) = (grados.get(i), lluvia.get(i)) {
            clima.insert((d, h), (g, ll));
        }
    }
    // Una hora sin viajes no aparece en los datos. Pero ocurrió, y fue un cero.
    let mut todas: Vec<Hora> = clima
        .into_iter()
        .flat_map(|((dia, hora), (grados, lluvia))| {
            let cuantos = &cuantos;
            (0..ESTACIONES.len()).map(move |estacion| Hora {
                estacion,
                dia,
                hora,
                grados,
                lluvia,
                viajes: cuantos.get(&(dia, hora, estacion)).copied().unwrap_or(0.0),
            })
        })
        .collect();
    todas.sort_by_key(|h| (h.dia, h.hora, h.estacion));
    Ok(todas)
}
