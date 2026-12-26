use encierro::jefe::{Final, Limites, encargar};
use std::path::Path;
use std::time::{Duration, Instant};

fn con(datos: &str) -> Final {
    let limites = Limites {
        tiempo: Duration::from_millis(1500),
        ..Limites::default()
    };
    encargar(
        Path::new(env!("CARGO_BIN_EXE_encierro")),
        datos.as_bytes(),
        limites,
    )
    .unwrap()
}

#[test]
fn el_trabajo_normal_sale() {
    assert_eq!(
        con("el hipopótamo ríe"),
        Final::Bien("3 palabras; la más larga, \"hipopótamo\"".into())
    );
}

#[test]
fn el_secreto_no_llega_al_obrero() {
    // CARGO_PKG_NAME hace de secreto: el jefe la tiene, el obrero no.
    assert!(std::env::var_os("CARGO_PKG_NAME").is_some());
    let Final::Bien(t) = con("TRAMPA clave CARGO_PKG_NAME") else {
        panic!()
    };
    assert_eq!(t, "no puede: NotFound");
}

#[test]
fn un_bucle_infinito_se_corta() {
    let t = Instant::now();
    assert_eq!(con("TRAMPA bucle"), Final::SinTiempo);
    assert!(t.elapsed() < Duration::from_secs(3));
}

#[test]
#[cfg(any(windows, target_os = "linux"))]
fn quien_pide_toda_la_memoria_se_cae_solo() {
    assert_eq!(con("TRAMPA memoria"), Final::Caido);
}

#[test]
fn hablar_sin_parar_o_enviar_ordenes_a_la_terminal_no_cuela() {
    assert_eq!(con("TRAMPA hablar"), Final::Raro);
    assert_eq!(con("TRAMPA terminal"), Final::Raro);
}
