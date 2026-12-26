use anyhow::{Context, Result, bail};
use biblioteca::config::Config;
use biblioteca::{Estado, Papel, abrir_base, aplicacion, crear_socio};
use std::time::Duration;
use tokio::net::TcpListener;
use tokio_util::sync::CancellationToken;
use tracing::info;
use tracing_subscriber::EnvFilter;

const GRACIA: Duration = Duration::from_secs(10);

#[tokio::main]
async fn main() -> Result<()> {
    let filtro = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("info,tower_http=debug"));
    tracing_subscriber::fmt()
        .with_env_filter(filtro)
        .with_writer(std::io::stderr)
        .init();
    let config = Config::leer(|nombre| std::env::var(nombre).ok())?;
    let base = abrir_base(&config.base)
        .await
        .with_context(|| format!("no se puede abrir {}", config.base))?;

    let argumentos: Vec<String> = std::env::args().skip(1).collect();
    match argumentos.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        [] => servir(config, base).await,
        ["bibliotecario", nombre] => {
            let clave = std::env::var("BIBLIOTECA_CLAVE").context("falta BIBLIOTECA_CLAVE")?;
            let id = crear_socio(&base, nombre, clave, Papel::Bibliotecario).await?;
            println!("{nombre} es bibliotecario, con el número {id}");
            Ok(())
        }
        _ => bail!("uso: biblioteca [bibliotecario NOMBRE]"),
    }
}

async fn servir(config: Config, base: sqlx::SqlitePool) -> Result<()> {
    let parar = CancellationToken::new();
    let app = aplicacion(Estado::nuevo(base.clone(), parar.clone()));
    let puerta = TcpListener::bind(config.direccion)
        .await
        .with_context(|| format!("no se puede escuchar en {}", config.direccion))?;
    info!("escuchando en http://{}", puerta.local_addr()?);

    let aviso = parar.clone();
    tokio::spawn(async move {
        pedir_parar().await;
        info!("cerrando");
        aviso.cancel();
    });
    let servidor = axum::serve(puerta, app)
        .with_graceful_shutdown(parar.clone().cancelled_owned())
        .into_future();
    let vencido = async {
        parar.cancelled().await;
        tokio::time::sleep(GRACIA).await;
    };
    tokio::select! {
        fin = servidor => fin?,
        () = vencido => tracing::warn!("quedaban peticiones a medias"),
    }
    base.close().await;
    info!("cerrado");
    Ok(())
}

/// Ctrl+C, o la señal con la que los contenedores piden terminar.
async fn pedir_parar() {
    let ctrl_c = async {
        if let Err(e) = tokio::signal::ctrl_c().await {
            tracing::error!("no se puede vigilar Ctrl+C: {e}");
            std::future::pending::<()>().await;
        }
    };
    #[cfg(unix)]
    let terminar = async {
        use tokio::signal::unix::{SignalKind, signal};
        match signal(SignalKind::terminate()) {
            Ok(mut s) => {
                s.recv().await;
            }
            Err(_) => std::future::pending().await,
        }
    };
    #[cfg(not(unix))]
    let terminar = std::future::pending::<()>();
    tokio::select! {
        () = ctrl_c => {}
        () = terminar => {}
    }
}
