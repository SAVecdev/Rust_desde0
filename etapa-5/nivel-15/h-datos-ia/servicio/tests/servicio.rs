use axum::body::Body;
use axum::http::Request;
use explora::{Azar, Clima, ESTACIONES, esperados};
use http_body_util::BodyExt;
use serde_json::Value;
use servicio::datos::Hora;
use servicio::{api, modelo::Modelo};
use std::sync::{Arc, LazyLock};
use tower::ServiceExt;

/// Datos pequeños hechos aquí mismo: la prueba no depende de ningún archivo.
static MODELO: LazyLock<Arc<Modelo>> = LazyLock::new(|| {
    let mut azar = Azar::nuevo(11);
    let mut horas = Vec::new();
    for dia in 0..200 {
        for hora in 0..24 {
            let grados = 5.0 + 20.0 * azar.uno();
            let lluvia = if azar.uno() < 0.2 {
                3.0 * azar.uno()
            } else {
                0.0
            };
            for (estacion, (_, peso)) in ESTACIONES.iter().enumerate() {
                let media = esperados(*peso, dia, hora, Clima { grados, lluvia });
                let viajes = (media + media.sqrt() * azar.normal()).round().max(0.0);
                horas.push(Hora {
                    estacion,
                    dia,
                    hora,
                    grados,
                    lluvia,
                    viajes,
                });
            }
        }
    }
    Arc::new(Modelo::entrenar(&horas))
});

async fn pedir(camino: &str) -> (u16, String) {
    let p = Request::get(camino).body(Body::empty()).unwrap();
    let r = api::rutas(MODELO.clone()).oneshot(p).await.unwrap();
    let codigo = r.status().as_u16();
    let b = r.into_body().collect().await.unwrap().to_bytes();
    (codigo, String::from_utf8_lossy(&b).into_owned())
}

async fn viajes(resto: &str) -> Value {
    let (codigo, t) = pedir(&format!("/prediccion?estacion=Playa&{resto}")).await;
    assert_eq!(codigo, 200, "{t}");
    serde_json::from_str(&t).unwrap()
}

#[test]
fn gana_a_la_costumbre() {
    let f = &MODELO.ficha;
    assert!(f.error_modelo < 0.8 * f.error_costumbre, "{f:?}");
}

/// Con números sueltos es fácil engañarse. Estas relaciones deben cumplirse siempre.
#[tokio::test]
async fn se_porta_con_sentido_comun() {
    let punta = viajes("dia_semana=1&hora=18&grados=22&lluvia=0").await;
    let madrugada = viajes("dia_semana=1&hora=3&grados=22&lluvia=0").await;
    let mojado = viajes("dia_semana=1&hora=18&grados=22&lluvia=2").await;
    let n = |v: &Value| v["viajes"].as_f64().unwrap();
    assert!(n(&punta) > 3.0 * n(&madrugada));
    assert!(n(&punta) > 1.5 * n(&mojado));
    assert_eq!(punta["fuera_de_lo_visto"], false);
}

#[tokio::test]
async fn avisa_cuando_no_ha_visto_nada_parecido() {
    let v = viajes("dia_semana=1&hora=18&grados=44&lluvia=0").await;
    assert_eq!(v["fuera_de_lo_visto"], true);
}

#[tokio::test]
async fn rechaza_preguntas_absurdas() {
    for (mala, codigo) in [
        (
            "/prediccion?estacion=Luna&dia_semana=1&hora=1&grados=1&lluvia=0",
            422,
        ),
        (
            "/prediccion?estacion=Playa&dia_semana=9&hora=1&grados=1&lluvia=0",
            422,
        ),
        (
            "/prediccion?estacion=Playa&dia_semana=1&hora=1&grados=NaN&lluvia=0",
            422,
        ),
        ("/prediccion?estacion=Playa", 400),
    ] {
        assert_eq!(pedir(mala).await.0, codigo, "{mala}");
    }
}
