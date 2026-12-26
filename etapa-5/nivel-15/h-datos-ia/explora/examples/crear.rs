//! Crea los datos en dos formatos: `datos/viajes.csv` y `datos/viajes.parquet`.
use polars::prelude::*;
use std::fs::{self, File};
use std::path::Path;
use std::time::Instant;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    fs::create_dir_all("datos")?;
    let (csv, parquet) = (
        Path::new("datos/viajes.csv"),
        Path::new("datos/viajes.parquet"),
    );
    let viajes = explora::crear_csv(csv)?;

    let t = Instant::now();
    let mut tabla = CsvReadOptions::default()
        .with_has_header(true)
        .try_into_reader_with_file_path(Some(csv.into()))?
        .finish()?;
    eprintln!("leer el CSV: {:?}", t.elapsed());
    ParquetWriter::new(File::create(parquet)?).finish(&mut tabla)?;

    let mb = |p: &Path| fs::metadata(p).map(|m| m.len() as f64 / 1e6);
    println!("{viajes} viajes");
    println!("CSV      {:>5.1} MB", mb(csv)?);
    println!("Parquet  {:>5.1} MB", mb(parquet)?);
    println!("{}", tabla.head(Some(4)));
    Ok(())
}
