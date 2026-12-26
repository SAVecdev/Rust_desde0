use axum::extract::{Path, Query, State};
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, PoisonError};
use tokio::net::TcpListener;

#[derive(Debug, Clone, Serialize)]
struct Libro {
    id: u32,
    titulo: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct LibroNuevo {
    titulo: String,
}

#[derive(Debug, Deserialize)]
struct Filtro {
    #[serde(default)]
    buscar: String,
}

#[derive(Debug)]
enum Error {
    NoEncontrado,
    Invalido(&'static str),
}

impl IntoResponse for Error {
    fn into_response(self) -> Response {
        let (estado, motivo) = match self {
            Self::NoEncontrado => (StatusCode::NOT_FOUND, "no existe"),
            Self::Invalido(motivo) => (StatusCode::UNPROCESSABLE_ENTITY, motivo),
        };
        (estado, Json(json!({ "error": motivo }))).into_response()
    }
}

type Catalogo = Arc<Mutex<BTreeMap<u32, Libro>>>;

async fn lista(State(catalogo): State<Catalogo>, Query(f): Query<Filtro>) -> Json<Vec<Libro>> {
    let libros = catalogo.lock().unwrap_or_else(PoisonError::into_inner);
    let encontrados = libros
        .values()
        .filter(|l| l.titulo.to_lowercase().contains(&f.buscar.to_lowercase()));
    Json(encontrados.cloned().collect())
}

async fn ver(State(catalogo): State<Catalogo>, Path(id): Path<u32>) -> Result<Json<Libro>, Error> {
    let libros = catalogo.lock().unwrap_or_else(PoisonError::into_inner);
    libros
        .get(&id)
        .cloned()
        .map(Json)
        .ok_or(Error::NoEncontrado)
}

async fn anadir(
    State(catalogo): State<Catalogo>,
    Json(nuevo): Json<LibroNuevo>,
) -> Result<impl IntoResponse, Error> {
    let titulo = nuevo.titulo.trim();
    if titulo.is_empty() {
        return Err(Error::Invalido("falta el título"));
    }
    let mut libros = catalogo.lock().unwrap_or_else(PoisonError::into_inner);
    let id = libros.last_key_value().map_or(1, |(ultimo, _)| ultimo + 1);
    let libro = Libro {
        id,
        titulo: titulo.to_string(),
    };
    libros.insert(id, libro.clone());
    let sitio = [(header::LOCATION, format!("/libros/{id}"))];
    Ok((StatusCode::CREATED, sitio, Json(libro)))
}

fn aplicacion(catalogo: Catalogo) -> Router {
    Router::new()
        .route("/libros", get(lista).post(anadir))
        .route("/libros/{id}", get(ver))
        .with_state(catalogo)
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let puerta = TcpListener::bind("127.0.0.1:0").await?;
    let libros = format!("http://{}/libros", puerta.local_addr()?);
    let app = aplicacion(Catalogo::default());
    tokio::spawn(async move { axum::serve(puerta, app).await });

    let cliente = reqwest::Client::new();
    for cuerpo in [
        json!({ "titulo": "Niebla" }),
        json!({ "titulo": "La colmena" }),
        json!({ "titulo": " " }),
        json!({ "título": "Nada" }),
    ] {
        let r = cliente.post(&libros).json(&cuerpo).send().await?;
        println!("{} {}", r.status().as_u16(), r.text().await?);
    }
    for ruta in ["?buscar=NIE", "/2", "/9"] {
        let r = cliente.get(format!("{libros}{ruta}")).send().await?;
        println!("{ruta}: {} {}", r.status().as_u16(), r.text().await?);
    }
    Ok(())
}
