use sqlx::sqlite::SqlitePoolOptions;
use sqlx::{Sqlite, SqlitePool, Transaction};

async fn mover(
    tx: &mut Transaction<'_, Sqlite>,
    de: &str,
    a: &str,
    n: i64,
) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE cuentas SET saldo = saldo + ? WHERE nombre = ?")
        .bind(n)
        .bind(a)
        .execute(&mut **tx)
        .await?;
    // El CHECK de la tabla no deja bajar de cero.
    sqlx::query("UPDATE cuentas SET saldo = saldo - ? WHERE nombre = ?")
        .bind(n)
        .bind(de)
        .execute(&mut **tx)
        .await?;
    Ok(())
}

async fn transferir(base: &SqlitePool, de: &str, a: &str, n: i64) -> Result<(), sqlx::Error> {
    let mut tx = base.begin().await?;
    mover(&mut tx, de, a, n).await?;
    tx.commit().await
}

async fn saldos(base: &SqlitePool) -> Result<Vec<(String, i64)>, sqlx::Error> {
    sqlx::query_as("SELECT nombre, saldo FROM cuentas ORDER BY nombre")
        .fetch_all(base)
        .await
}

#[tokio::main]
async fn main() -> Result<(), sqlx::Error> {
    let base = SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await?;
    sqlx::raw_sql(
        "CREATE TABLE cuentas (nombre TEXT PRIMARY KEY, saldo INTEGER NOT NULL CHECK (saldo >= 0)) STRICT;
         INSERT INTO cuentas VALUES ('Ana', 100), ('Luis', 0);",
    )
    .execute(&base)
    .await?;

    println!("{:?}", transferir(&base, "Ana", "Luis", 30).await.is_ok());
    println!("{:?}", saldos(&base).await?);
    println!(
        "{}",
        transferir(&base, "Ana", "Luis", 500).await.unwrap_err()
    );
    println!("{:?}", saldos(&base).await?);
    Ok(())
}
