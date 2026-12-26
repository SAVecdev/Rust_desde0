use sqlx::SqlitePool;
use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions};
use std::str::FromStr;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// Abre la base de datos, la crea si no existe y la pone al día.
///
/// # Errors
///
/// Falla si la dirección no es válida, no se puede abrir el archivo o una
/// migración no se puede aplicar.
pub async fn abrir_base(direccion: &str) -> Result<SqlitePool, sqlx::Error> {
    let opciones = SqliteConnectOptions::from_str(direccion)?
        .create_if_missing(true)
        .foreign_keys(true)
        .journal_mode(SqliteJournalMode::Wal)
        .busy_timeout(Duration::from_secs(5));
    let base = SqlitePoolOptions::new()
        .max_connections(8)
        .acquire_timeout(Duration::from_secs(5))
        .connect_with(opciones)
        .await?;
    sqlx::migrate!("./migraciones").run(&base).await?;
    Ok(base)
}

/// Segundos desde 1970.
pub(crate) fn ahora() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_secs()).unwrap_or(i64::MAX))
}
