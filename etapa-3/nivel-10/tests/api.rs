//! La API entera, sin abrir ningún puerto y con una base de datos de verdad.

use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use biblioteca::{Estado, Papel, abrir_base, aplicacion, crear_socio};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};
use tokio_util::sync::CancellationToken;
use tower::ServiceExt;

const CLAVE: &str = "una clave bien larga";

/// Una biblioteca vacía en su propio archivo, que se borra al terminar.
struct Prueba {
    app: Router,
    archivo: PathBuf,
    parar: CancellationToken,
}

impl Prueba {
    async fn nueva() -> Self {
        static NUMERO: AtomicU32 = AtomicU32::new(0);
        let n = NUMERO.fetch_add(1, Ordering::Relaxed);
        let archivo =
            std::env::temp_dir().join(format!("biblioteca-{}-{n}.db", std::process::id()));
        let base = abrir_base(&format!("sqlite://{}", archivo.display()))
            .await
            .unwrap();
        crear_socio(&base, "marta", CLAVE.into(), Papel::Bibliotecario)
            .await
            .unwrap();
        let parar = CancellationToken::new();
        let app = aplicacion(Estado::nuevo(base, parar.clone()));
        Self {
            app,
            archivo,
            parar,
        }
    }

    async fn pedir(
        &self,
        metodo: &str,
        ruta: &str,
        token: Option<&str>,
        cuerpo: Option<Value>,
    ) -> (StatusCode, Value) {
        let mut peticion = Request::builder().method(metodo).uri(ruta);
        if let Some(token) = token {
            peticion = peticion.header(header::AUTHORIZATION, format!("Bearer {token}"));
        }
        let cuerpo = match cuerpo {
            Some(json) => {
                peticion = peticion.header(header::CONTENT_TYPE, "application/json");
                Body::from(json.to_string())
            }
            None => Body::empty(),
        };
        let respuesta = self
            .app
            .clone()
            .oneshot(peticion.body(cuerpo).unwrap())
            .await
            .unwrap();
        let estado = respuesta.status();
        let bytes = respuesta.into_body().collect().await.unwrap().to_bytes();
        (
            estado,
            serde_json::from_slice(&bytes).unwrap_or(Value::Null),
        )
    }

    async fn entrar(&self, nombre: &str) -> String {
        let datos = json!({ "nombre": nombre, "clave": CLAVE });
        let (estado, cuerpo) = self.pedir("POST", "/sesiones", None, Some(datos)).await;
        assert_eq!(estado, StatusCode::CREATED);
        cuerpo["token"].as_str().unwrap().to_string()
    }

    async fn socio(&self, nombre: &str) -> String {
        let datos = json!({ "nombre": nombre, "clave": CLAVE });
        let (estado, _) = self.pedir("POST", "/socios", None, Some(datos)).await;
        assert_eq!(estado, StatusCode::CREATED);
        self.entrar(nombre).await
    }

    async fn libro(&self, titulo: &str, ejemplares: u16) -> i64 {
        let marta = self.entrar("marta").await;
        let datos = json!({ "titulo": titulo, "autor": "Alguien", "ejemplares": ejemplares });
        let (estado, cuerpo) = self
            .pedir("POST", "/libros", Some(&marta), Some(datos))
            .await;
        assert_eq!(estado, StatusCode::CREATED);
        cuerpo["id"].as_i64().unwrap()
    }
}

impl Drop for Prueba {
    fn drop(&mut self) {
        for final_ in ["", "-wal", "-shm"] {
            let _ = std::fs::remove_file(format!("{}{final_}", self.archivo.display()));
        }
    }
}

#[tokio::test]
async fn el_ciclo_completo_de_un_prestamo() {
    let p = Prueba::nueva().await;
    let libro = p.libro("Niebla", 1).await;
    let ana = p.socio("ana").await;

    let peticion = json!({ "libro_id": libro });
    let (estado, prestamo) = p
        .pedir("POST", "/prestamos", Some(&ana), Some(peticion))
        .await;
    assert_eq!(estado, StatusCode::CREATED);
    assert_eq!(prestamo["titulo"], "Niebla");
    let (_, visto) = p
        .pedir("GET", &format!("/libros/{libro}"), None, None)
        .await;
    assert_eq!(visto["disponibles"], 0);

    let ruta = format!("/prestamos/{}", prestamo["id"]);
    let (estado, _) = p.pedir("DELETE", &ruta, Some(&ana), None).await;
    assert_eq!(estado, StatusCode::NO_CONTENT);
    let (_, visto) = p
        .pedir("GET", &format!("/libros/{libro}"), None, None)
        .await;
    assert_eq!(visto["disponibles"], 1);
    let (estado, _) = p.pedir("DELETE", &ruta, Some(&ana), None).await;
    assert_eq!(estado, StatusCode::NOT_FOUND, "ya estaba devuelto");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn el_ultimo_ejemplar_se_presta_una_sola_vez() {
    let p = Prueba::nueva().await;
    let libro = p.libro("Niebla", 1).await;
    let mut socios = Vec::new();
    for n in 0..8 {
        socios.push(p.socio(&format!("socio-{n}")).await);
    }
    let intentos = socios.iter().map(|token| {
        let peticion = json!({ "libro_id": libro });
        p.pedir("POST", "/prestamos", Some(token), Some(peticion))
    });
    let mut estados: Vec<_> = futures::future::join_all(intentos)
        .await
        .into_iter()
        .map(|(estado, _)| estado.as_u16())
        .collect();
    estados.sort_unstable();
    assert_eq!(estados, [201, 409, 409, 409, 409, 409, 409, 409]);
}

#[tokio::test]
async fn hay_un_maximo_de_tres_y_no_se_repite_libro() {
    let p = Prueba::nueva().await;
    let ana = p.socio("ana").await;
    let mut libros = Vec::new();
    for n in 0..4 {
        libros.push(p.libro(&format!("Tomo {n}"), 5).await);
    }
    let pedir = |id: i64| {
        p.pedir(
            "POST",
            "/prestamos",
            Some(&ana),
            Some(json!({ "libro_id": id })),
        )
    };
    assert_eq!(pedir(libros[0]).await.0, StatusCode::CREATED);
    let (estado, cuerpo) = pedir(libros[0]).await;
    assert_eq!(estado, StatusCode::CONFLICT);
    assert_eq!(cuerpo["error"], "ya tienes ese libro");
    assert_eq!(pedir(libros[1]).await.0, StatusCode::CREATED);
    assert_eq!(pedir(libros[2]).await.0, StatusCode::CREATED);
    let (estado, cuerpo) = pedir(libros[3]).await;
    assert_eq!(estado, StatusCode::CONFLICT);
    assert_eq!(cuerpo["error"], "ya tienes tres libros");
}

#[tokio::test]
async fn cada_cual_puede_lo_suyo() {
    let p = Prueba::nueva().await;
    let libro = p.libro("Niebla", 2).await;
    let ana = p.socio("ana").await;
    let luis = p.socio("luis").await;

    let nuevo = json!({ "titulo": "X", "autor": "Y", "ejemplares": 1 });
    for (token, esperado) in [
        (None, StatusCode::UNAUTHORIZED),
        (Some("inventado"), StatusCode::UNAUTHORIZED),
        (Some(ana.as_str()), StatusCode::FORBIDDEN),
    ] {
        let (estado, _) = p.pedir("POST", "/libros", token, Some(nuevo.clone())).await;
        assert_eq!(estado, esperado);
    }

    let peticion = json!({ "libro_id": libro });
    let (_, de_ana) = p
        .pedir("POST", "/prestamos", Some(&ana), Some(peticion))
        .await;
    let ruta = format!("/prestamos/{}", de_ana["id"]);
    let (estado, _) = p.pedir("DELETE", &ruta, Some(&luis), None).await;
    assert_eq!(estado, StatusCode::NOT_FOUND, "Luis no devuelve lo de Ana");
    let (_, de_luis) = p.pedir("GET", "/prestamos", Some(&luis), None).await;
    assert_eq!(de_luis, json!([]));
}

#[tokio::test]
async fn salir_invalida_el_token() {
    let p = Prueba::nueva().await;
    let ana = p.socio("ana").await;
    let (estado, _) = p.pedir("DELETE", "/sesiones", Some(&ana), None).await;
    assert_eq!(estado, StatusCode::NO_CONTENT);
    let (estado, _) = p.pedir("GET", "/prestamos", Some(&ana), None).await;
    assert_eq!(estado, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn una_clave_mala_y_un_nombre_inventado_se_ven_igual() {
    let p = Prueba::nueva().await;
    let mala = json!({ "nombre": "marta", "clave": "otra clave distinta" });
    let nadie = json!({ "nombre": "nadie", "clave": "otra clave distinta" });
    let a = p.pedir("POST", "/sesiones", None, Some(mala)).await;
    let b = p.pedir("POST", "/sesiones", None, Some(nadie)).await;
    assert_eq!(a.0, StatusCode::UNAUTHORIZED);
    assert_eq!(a, b);
}

#[tokio::test]
async fn lo_que_entra_mal_se_rechaza_con_un_motivo() {
    let p = Prueba::nueva().await;
    let marta = p.entrar("marta").await;
    for (datos, motivo) in [
        (
            json!({ "titulo": "  ", "autor": "Y", "ejemplares": 1 }),
            "falta el título",
        ),
        (
            json!({ "titulo": "X", "autor": "Y", "ejemplares": 0 }),
            "al menos un ejemplar",
        ),
        (
            json!({ "titulo": "X", "autor": "Y", "ejemplares": -1 }),
            "ejemplares",
        ),
        (
            json!({ "titulo": "X", "autor": "Y", "ejemplares": 1, "id": 7 }),
            "id",
        ),
    ] {
        let (estado, cuerpo) = p.pedir("POST", "/libros", Some(&marta), Some(datos)).await;
        assert_eq!(estado, StatusCode::UNPROCESSABLE_ENTITY);
        let error = cuerpo["error"].as_str().unwrap();
        assert!(error.contains(motivo), "{error}");
    }
    for ruta in ["/libros/99", "/libros/abc", "/nada"] {
        let (estado, cuerpo) = p.pedir("GET", ruta, None, None).await;
        assert_eq!(estado, StatusCode::NOT_FOUND);
        assert_eq!(cuerpo["error"], "no existe");
    }
}

#[tokio::test]
async fn buscar_no_ejecuta_lo_que_se_busca() {
    let p = Prueba::nueva().await;
    p.libro("Niebla", 1).await;
    p.libro("La colmena", 1).await;
    let (_, todos) = p.pedir("GET", "/libros?buscar=nieb", None, None).await;
    assert_eq!(todos.as_array().unwrap().len(), 1);
    let ataque = "/libros?buscar=%27%20OR%201%3D1%20--";
    let (estado, nada) = p.pedir("GET", ataque, None, None).await;
    assert_eq!(estado, StatusCode::OK);
    assert_eq!(nada, json!([]));
}

#[tokio::test]
async fn devolver_avisa_a_quien_escucha() {
    let p = Prueba::nueva().await;
    let libro = p.libro("Niebla", 1).await;
    let ana = p.socio("ana").await;
    let peticion = Request::get("/avisos").body(Body::empty()).unwrap();
    let respuesta = p.app.clone().oneshot(peticion).await.unwrap();
    let mut avisos = respuesta.into_body();

    let cuerpo = json!({ "libro_id": libro });
    let (_, prestamo) = p
        .pedir("POST", "/prestamos", Some(&ana), Some(cuerpo))
        .await;
    let ruta = format!("/prestamos/{}", prestamo["id"]);
    p.pedir("DELETE", &ruta, Some(&ana), None).await;

    let trozo = avisos.frame().await.unwrap().unwrap().into_data().unwrap();
    let texto = String::from_utf8(trozo.to_vec()).unwrap();
    assert!(texto.contains("event: disponible"), "{texto}");
    assert!(texto.contains(&format!("{{\"libro_id\":{libro}}}")));

    p.parar.cancel();
    assert!(avisos.frame().await.is_none(), "al parar, se cierra");
}
