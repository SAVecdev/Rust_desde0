//! ¿Dónde falla? Un solo número de error esconde demasiado.
use explora::{Clima, ESTACIONES, esperados};
use servicio::{datos, modelo::Modelo};
use std::path::Path;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let horas = datos::horas(Path::new("../explora/datos/viajes.parquet"))?;
    let modelo = Modelo::entrenar(&horas);
    println!("{:#?}\n", modelo.ficha);
    let futuro: Vec<_> = horas
        .iter()
        .filter(|h| h.dia >= modelo.ficha.entrenado_hasta_el_dia)
        .collect();
    // En la vida real esta columna no existe. Aquí sabemos cómo se hicieron los datos.
    let verdad = |h: &datos::Hora| {
        let clima = Clima {
            grados: h.grados,
            lluvia: h.lluvia,
        };
        esperados(ESTACIONES[h.estacion].1, h.dia, h.hora, clima)
    };
    println!(
        "{:<22}{:>8}{:>12}{:>9}{:>9}",
        "grupo", "viajes", "costumbre", "modelo", "tope"
    );
    let grupo = |nombre: &str, si: &dyn Fn(&datos::Hora) -> bool| {
        let suyos: Vec<_> = futuro.iter().filter(|h| si(h)).collect();
        let media = |f: &dyn Fn(&datos::Hora) -> f64| {
            suyos.iter().map(|h| f(h)).sum::<f64>() / suyos.len().max(1) as f64
        };
        let error = |f: &dyn Fn(&datos::Hora) -> f64| media(&|h| (f(h) - h.viajes).abs());
        println!(
            "{nombre:<22}{:>8.1}{:>12.2}{:>9.2}{:>9.2}",
            media(&|h| h.viajes),
            error(&|h| modelo.predecir(h).lo_habitual),
            error(&|h| modelo.predecir(h).viajes),
            error(&verdad)
        );
    };
    grupo("todo", &|_| true);
    grupo("sin lluvia", &|h| h.lluvia == 0.0);
    grupo("con lluvia", &|h| h.lluvia > 0.0);
    grupo("frío, menos de 5 °C", &|h| h.grados < 5.0);
    grupo("hora punta", &|h| {
        h.dia % 7 < 5 && [8, 18].contains(&h.hora)
    });
    for (i, (nombre, _)) in ESTACIONES.iter().enumerate() {
        grupo(nombre, &|h| h.estacion == i);
    }
    Ok(())
}
