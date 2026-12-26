use sqlx::sqlite::SqlitePoolOptions;

#[derive(Debug, sqlx::FromRow)]
struct Libro {
    id: i64,
    titulo: String,
    nota: Option<f64>,
}

#[tokio::main]
async fn main() -> Result<(), sqlx::Error> {
    let base = SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await?;
    sqlx::query(
        "CREATE TABLE libros (id INTEGER PRIMARY KEY, titulo TEXT NOT NULL, nota REAL) STRICT",
    )
    .execute(&base)
    .await?;

    for (titulo, nota) in [("Niebla", Some(8.5)), ("Nada", None)] {
        let hecho = sqlx::query("INSERT INTO libros (titulo, nota) VALUES (?, ?)")
            .bind(titulo)
            .bind(nota)
            .execute(&base)
            .await?;
        println!("{titulo}: {} fila", hecho.rows_affected());
    }

    let libros: Vec<Libro> = sqlx::query_as("SELECT id, titulo, nota FROM libros ORDER BY id")
        .fetch_all(&base)
        .await?;
    for l in &libros {
        println!("{} {} {:?}", l.id, l.titulo, l.nota);
    }
    let cuantos: i64 = sqlx::query_scalar("SELECT count(*) FROM libros")
        .fetch_one(&base)
        .await?;
    println!("hay {cuantos}");
    Ok(())
}
