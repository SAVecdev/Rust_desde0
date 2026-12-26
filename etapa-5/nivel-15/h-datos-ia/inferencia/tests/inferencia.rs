use axum::body::Body;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use inferencia::cifras::{PIXELES, muchas, pintar};
use inferencia::modelo::Modelo;
use inferencia::{api, lotes};
use std::time::Duration;
use tower::ServiceExt;

fn cola(tamaño: usize, espera: u64) -> lotes::Cola {
    let ajustes = lotes::Ajustes {
        lote: 32,
        espera: Duration::from_millis(espera),
        cola: tamaño,
    };
    lotes::Cola::abrir(Modelo::cargar().unwrap(), ajustes)
}

#[test]
fn acierta_con_cifras_que_no_ha_visto() {
    let (cifras, dibujos) = muchas(9, 2_000);
    let dice = Modelo::cargar().unwrap().clasificar(&dibujos).unwrap();
    let bien = dice
        .iter()
        .zip(&cifras)
        .filter(|(d, c)| d.cifra == **c as usize)
        .count();
    assert!(bien > 1_700, "solo {bien} de 2000");
}

#[test]
fn da_lo_mismo_de_una_en_una_que_juntas() {
    let modelo = Modelo::cargar().unwrap();
    let (_, dibujos) = muchas(4, 50);
    let juntas = modelo.clasificar(&dibujos).unwrap();
    for (d, j) in dibujos.chunks(PIXELES).zip(juntas) {
        let sola = modelo.clasificar(d).unwrap()[0];
        assert_eq!(sola.cifra, j.cifra, "\n{}", pintar(d));
        assert!((sola.confianza - j.confianza).abs() < 1e-4);
    }
}

#[tokio::test]
async fn cada_uno_recibe_su_respuesta_y_no_la_de_otro() {
    let cola = cola(256, 5);
    let (_, dibujos) = muchas(5, 200);
    let solas = Modelo::cargar().unwrap().clasificar(&dibujos).unwrap();
    let tareas: Vec<_> = dibujos
        .chunks(PIXELES)
        .map(|d| {
            let (cola, d) = (cola.clone(), d.to_vec());
            tokio::spawn(async move { cola.pedir(d).await.unwrap().cifra })
        })
        .collect();
    for (tarea, sola) in tareas.into_iter().zip(solas) {
        assert_eq!(tarea.await.unwrap(), sola.cifra);
    }
}

#[tokio::test]
async fn cuando_no_cabe_mas_lo_dice() {
    let cola = cola(1, 200);
    let pedir = || {
        let cola = cola.clone();
        tokio::spawn(async move { cola.pedir(vec![0.0; PIXELES]).await })
    };
    let mut llenas = 0;
    for t in (0..200).map(|_| pedir()).collect::<Vec<_>>() {
        llenas += usize::from(t.await.unwrap() == Err(lotes::Fallo::Llena));
    }
    assert!(llenas > 0);
}

async fn enviar(cuerpo: String) -> (StatusCode, String) {
    let p = Request::post("/clasificar").header("content-type", "application/json");
    let r = api::rutas(cola(8, 1))
        .oneshot(p.body(Body::from(cuerpo)).unwrap())
        .await
        .unwrap();
    let codigo = r.status();
    let b = r.into_body().collect().await.unwrap().to_bytes();
    (codigo, String::from_utf8_lossy(&b).into_owned())
}

#[tokio::test]
async fn la_puerta_no_deja_pasar_cualquier_cosa() {
    let (cifras, dibujos) = muchas(6, 1);
    let (codigo, texto) = enviar(serde_json::json!({ "pixeles": dibujos }).to_string()).await;
    assert_eq!(codigo, StatusCode::OK);
    assert!(
        texto.contains(&format!("\"cifra\":{}", cifras[0])),
        "{texto}"
    );
    for (malo, codigo) in [
        ("{\"pixeles\":[]}".to_string(), 422),
        (
            serde_json::json!({ "pixeles": vec![7.0; PIXELES] }).to_string(),
            422,
        ),
        ("hola".to_string(), 400),
        (format!("{{\"pixeles\":[{}0]}}", "0,".repeat(9000)), 413),
    ] {
        assert_eq!(enviar(malo).await.0.as_u16(), codigo);
    }
}
