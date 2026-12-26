//! La misma pregunta, antes y después de que Polars la piense.
use polars::prelude::*;
use std::time::Instant;

fn pregunta(tabla: LazyFrame) -> LazyFrame {
    tabla
        .group_by([col("estacion")])
        .agg([col("minutos").mean()])
        .filter(col("estacion").eq(lit("Playa")))
        .select([col("minutos")])
}

fn main() -> PolarsResult<()> {
    let parquet = || LazyFrame::scan_parquet("datos/viajes.parquet".into(), Default::default());
    println!(
        "LO QUE ESCRIBISTE\n{}\n",
        pregunta(parquet()?).describe_plan()?
    );
    println!(
        "LO QUE HARÁ\n{}\n",
        pregunta(parquet()?).describe_optimized_plan()?
    );

    let cronometrar = |nombre: &str, f: &dyn Fn() -> PolarsResult<DataFrame>| {
        let mejor = (0..5).map(|_| {
            let t = Instant::now();
            f().map(|_| t.elapsed())
        });
        let mejor = mejor.collect::<PolarsResult<Vec<_>>>()?.into_iter().min();
        eprintln!("{nombre:<32}{:?}", mejor.unwrap_or_default());
        PolarsResult::Ok(())
    };
    cronometrar("CSV entero y luego preguntar", &|| {
        let todo = CsvReadOptions::default()
            .try_into_reader_with_file_path(Some("datos/viajes.csv".into()))?
            .finish()?;
        pregunta(todo.lazy()).collect()
    })?;
    cronometrar("CSV perezoso", &|| {
        pregunta(LazyCsvReader::new("datos/viajes.csv".into()).finish()?).collect()
    })?;
    cronometrar("Parquet perezoso", &|| pregunta(parquet()?).collect())
}
