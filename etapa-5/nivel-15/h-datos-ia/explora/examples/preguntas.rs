//! Tres preguntas a 757 441 viajes.
use polars::prelude::*;

fn viajes() -> PolarsResult<LazyFrame> {
    LazyFrame::scan_parquet("datos/viajes.parquet".into(), Default::default())
}

fn main() -> PolarsResult<()> {
    // 1. ¿Qué estaciones se usan más, y cuánto dura un viaje típico?
    let por_estacion = viajes()?
        .group_by([col("estacion")])
        .agg([
            len().alias("viajes"),
            col("minutos").null_count().alias("sin_anotar"),
            col("minutos").mean().alias("media"),
            col("minutos").median().alias("mediana"),
        ])
        .sort(
            ["viajes"],
            SortMultipleOptions::default().with_order_descending(true),
        );
    println!("{}", por_estacion.collect()?);

    // 2. ¿A qué hora sale la gente, entre semana y en fin de semana?
    let laborable = (col("dia") % lit(7)).lt(lit(5));
    let por_hora = viajes()?
        .with_columns([laborable.alias("laborable")])
        .group_by([col("laborable"), col("hora")])
        .agg([len().alias("viajes"), col("dia").n_unique().alias("dias")])
        .with_columns([(col("viajes").cast(DataType::Float64) / col("dias")).alias("al_dia")])
        .sort(["laborable", "hora"], Default::default())
        .collect()?;
    let al_dia: Vec<f64> = por_hora
        .column("al_dia")?
        .f64()?
        .into_no_null_iter()
        .collect();
    let (finde, semana) = al_dia.split_at(24);
    for (nombre, valores) in [("lunes a viernes", semana), ("fin de semana", finde)] {
        let dibujo: String = valores.iter().map(|v| barra(*v / 130.0)).collect();
        println!("{nombre:<16}{dibujo}");
    }

    // 3. ¿Cuánto espanta la lluvia? Viajes por hora, con y sin.
    let lluvia = viajes()?
        .with_columns([col("lluvia").gt(lit(0.0)).alias("llueve")])
        .group_by([col("llueve")])
        .agg([
            len().alias("viajes"),
            (col("dia") * lit(24) + col("hora"))
                .n_unique()
                .alias("horas"),
        ])
        .with_columns([(col("viajes") / col("horas")).alias("por_hora")])
        .sort(["llueve"], Default::default());
    println!("{}", lluvia.collect()?);
    Ok(())
}

fn barra(altura: f64) -> char {
    const B: [char; 9] = [' ', '▁', '▂', '▃', '▄', '▅', '▆', '▇', '█'];
    B[((altura * 8.0).round() as usize).min(8)]
}
