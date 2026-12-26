use axum::Router;
use axum::http::StatusCode;
use axum::routing::get;
use reqwest::{RequestBuilder, Response};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;
use tokio::net::TcpListener;

fn merece_otro_intento(r: &Result<Response, reqwest::Error>) -> bool {
    match r {
        Ok(r) => matches!(r.status().as_u16(), 429 | 502 | 503 | 504),
        Err(e) => e.is_connect() || e.is_timeout(),
    }
}

/// Entre la mitad y el total de `base × 2^intento`, con un techo.
fn espera(intento: u32, base: Duration, azar: u8) -> Duration {
    let total = base
        .saturating_mul(2_u32.saturating_pow(intento))
        .min(Duration::from_secs(5));
    total / 2 + total / 2 * u32::from(azar) / 255
}

async fn insistir(peticion: RequestBuilder, intentos: u32) -> anyhow::Result<Response> {
    for intento in 0.. {
        let copia = peticion
            .try_clone()
            .ok_or_else(|| anyhow::anyhow!("el cuerpo no se puede repetir"))?;
        let r = copia.send().await;
        if intento + 1 >= intentos || !merece_otro_intento(&r) {
            return Ok(r?);
        }
        let mut azar = [0_u8];
        getrandom::fill(&mut azar)?;
        // Si el servicio dice cuánto esperar, manda él.
        let pedida = r.ok().and_then(|r| {
            let segundos = r
                .headers()
                .get("retry-after")?
                .to_str()
                .ok()?
                .parse()
                .ok()?;
            Some(Duration::from_secs(segundos))
        });
        let pausa = pedida.unwrap_or_else(|| espera(intento, Duration::from_millis(20), azar[0]));
        println!("intento {} fallido", intento + 1);
        tokio::time::sleep(pausa).await;
    }
    unreachable!("el bucle solo termina con return")
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    static VECES: AtomicU32 = AtomicU32::new(0);
    let app = Router::new()
        .route(
            "/precio",
            get(async || match VECES.fetch_add(1, Ordering::Relaxed) {
                0 | 1 => (StatusCode::SERVICE_UNAVAILABLE, "ahora no"),
                _ => (StatusCode::OK, "450"),
            }),
        )
        .route("/nada", get(async || StatusCode::NOT_FOUND));
    let puerta = TcpListener::bind("127.0.0.1:0").await?;
    let base = format!("http://{}", puerta.local_addr()?);
    tokio::spawn(async move { axum::serve(puerta, app).await });

    let cliente = reqwest::Client::builder()
        .timeout(Duration::from_secs(1))
        .build()?;
    let r = insistir(cliente.get(format!("{base}/precio")), 5).await?;
    println!("{} {}", r.status(), r.text().await?);
    let r = insistir(cliente.get(format!("{base}/nada")), 5).await?;
    println!("{}, a la primera", r.status());
    Ok(())
}
