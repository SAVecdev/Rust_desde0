//! Consola para practicar SQL sin instalar nada.
//!
//! Cada ejecución empieza con los mismos datos, los de `datos/inicio.sql`, en
//! memoria. Rompe lo que quieras.
//!
//! Con un argumento, lo ejecuta y sale. Sin argumentos, pregunta: cada
//! instrucción termina en punto y coma.

use futures::TryStreamExt;
use sqlx::sqlite::{SqliteRow, SqliteValueRef};
use sqlx::{AssertSqlSafe, Column, Connection, Row, SqliteConnection, TypeInfo, ValueRef};
use std::io::{BufRead, Write};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let mut base = SqliteConnection::connect("sqlite::memory:").await?;
    sqlx::raw_sql(include_str!("../datos/inicio.sql"))
        .execute(&mut base)
        .await?;

    if let Some(sql) = std::env::args().nth(1) {
        println!("{}", ejecutar(&mut base, &sql).await);
        return Ok(());
    }
    let mut pendiente = String::new();
    print!("sql> ");
    std::io::stdout().flush()?;
    for linea in std::io::stdin().lock().lines() {
        pendiente.push_str(&linea?);
        pendiente.push('\n');
        if pendiente.trim_end().ends_with(';') {
            println!("{}", ejecutar(&mut base, &pendiente).await);
            pendiente.clear();
        }
        print!(
            "{}",
            if pendiente.is_empty() {
                "sql> "
            } else {
                "...> "
            }
        );
        std::io::stdout().flush()?;
    }
    Ok(())
}

async fn ejecutar(base: &mut SqliteConnection, sql: &str) -> String {
    // Aquí ejecutar lo que escriba la persona es justo lo que se quiere.
    let mut resultados = sqlx::raw_sql(AssertSqlSafe(sql)).fetch_many(base);
    let (mut filas, mut cambiadas) = (Vec::new(), 0);
    loop {
        match resultados.try_next().await {
            Ok(Some(sqlx::Either::Left(hecho))) => cambiadas = hecho.rows_affected(),
            Ok(Some(sqlx::Either::Right(fila))) => filas.push(fila),
            Ok(None) => break,
            Err(sqlx::Error::Database(e)) => return format!("error: {}", e.message()),
            Err(e) => return format!("error: {e}"),
        }
    }
    match filas.first() {
        Some(_) => tabla(&filas),
        None => format!("sin filas que enseñar ({cambiadas} cambiadas)"),
    }
}

fn tabla(filas: &[SqliteRow]) -> String {
    let nombres = filas[0].columns().iter().map(|c| c.name().to_string());
    let mut celdas: Vec<Vec<String>> = vec![nombres.collect()];
    celdas.extend(filas.iter().map(|fila| {
        (0..fila.len())
            .map(|i| fila.try_get_raw(i).map_or("?".into(), texto))
            .collect()
    }));
    let anchos: Vec<usize> = (0..celdas[0].len())
        .map(|i| {
            celdas
                .iter()
                .map(|f| f[i].chars().count())
                .max()
                .unwrap_or(0)
        })
        .collect();
    let mut lineas: Vec<String> = celdas
        .iter()
        .map(|fila| {
            let partes = fila.iter().zip(&anchos).map(|(c, a)| format!("{c:<a$}"));
            partes
                .collect::<Vec<_>>()
                .join(" │ ")
                .trim_end()
                .to_string()
        })
        .collect();
    let raya: Vec<String> = anchos.iter().map(|a| "─".repeat(*a)).collect();
    lineas.insert(1, raya.join("─┼─"));
    lineas.join("\n")
}

fn texto(valor: SqliteValueRef<'_>) -> String {
    use sqlx::{Decode, Sqlite};
    if valor.is_null() {
        return "NULL".into();
    }
    let tipo = valor.type_info().name().to_string();
    match tipo.as_str() {
        "INTEGER" => <i64 as Decode<Sqlite>>::decode(valor).map(|n| n.to_string()),
        "REAL" => <f64 as Decode<Sqlite>>::decode(valor).map(|n| n.to_string()),
        "TEXT" => <String as Decode<Sqlite>>::decode(valor),
        otro => Ok(format!("({otro})")),
    }
    .unwrap_or_else(|e| format!("({e})"))
}
