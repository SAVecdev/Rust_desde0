//! Partidas enteras, sin ventana y a toda velocidad.
use bevy::prelude::*;
use bevy::state::app::StatesPlugin;
use bevy::time::TimeUpdateStrategy;
use juego::*;
use std::time::Duration;

fn partida(semilla: u64) -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, StatesPlugin, Reglas))
        .insert_resource(Azar(semilla))
        // Cada vuelta dura un sesentavo, tarde lo que tarde de verdad.
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_micros(
            16_667,
        )));
    app.update();
    fase(&mut app, Fase::Jugando);
    app
}

fn fase(app: &mut App, f: Fase) {
    app.world_mut().resource_mut::<NextState<Fase>>().set(f);
    app.update();
}

fn marcador(app: &App) -> Marcador {
    app.world().resource::<Marcador>().clone()
}

fn sitio<C: Component>(app: &mut App) -> Vec<Vec2> {
    let mundo = app.world_mut();
    let mut q = mundo.query_filtered::<&Transform, With<C>>();
    q.iter(mundo).map(|t| t.translation.truncate()).collect()
}

/// Un robot sencillo: va a la nuez más cercana y se aparta de los erizos.
fn robot(app: &mut App) {
    let aqui = sitio::<Ardilla>(app)[0];
    let nueces = sitio::<Nuez>(app);
    let meta = nueces
        .into_iter()
        .min_by(|a, b| aqui.distance(*a).total_cmp(&aqui.distance(*b)));
    let mut rumbo = (meta.unwrap_or(aqui) - aqui).normalize_or_zero();
    for e in sitio::<Erizo>(app) {
        let lejos = aqui - e;
        if lejos.length() < 90.0 {
            rumbo += lejos.normalize_or_zero() * 1.6;
        }
    }
    app.world_mut().resource_mut::<Mando>().0 = rumbo;
}

#[test]
fn sin_moverse_se_acaba_el_tiempo_o_las_vidas() {
    let mut app = partida(1);
    for _ in 0..60 * 50 {
        app.update();
    }
    assert_eq!(*app.world().resource::<State<Fase>>().get(), Fase::Fin);
}

#[test]
fn un_robot_juega_y_nada_se_rompe() {
    let mut resultados = Vec::new();
    for semilla in 1..=5 {
        let mut app = partida(semilla);
        let mut pasos = 0;
        while *app.world().resource::<State<Fase>>().get() == Fase::Jugando && pasos < 60 * 300 {
            robot(&mut app);
            app.update();
            pasos += 1;
            assert_eq!(sitio::<Nuez>(&mut app).len(), 3, "siempre hay tres nueces");
            for p in sitio::<Erizo>(&mut app) {
                assert!(p.abs().cmple(MITAD).all(), "un erizo se ha escapado: {p}");
            }
            let m = marcador(&app);
            assert_eq!(sitio::<Erizo>(&mut app).len() as u32, m.nivel);
        }
        let m = marcador(&app);
        assert!(m.puntos > 5, "el robot debería merendar: {m:?}");
        assert_eq!(m.record, m.puntos);
        resultados.push((m.puntos, pasos / 60));
    }
    println!("(nueces, segundos) por partida: {resultados:?}");
}

#[test]
fn la_misma_semilla_da_la_misma_partida() {
    let jugar = || {
        let mut app = partida(99);
        for _ in 0..600 {
            robot(&mut app);
            app.update();
        }
        (marcador(&app), sitio::<Erizo>(&mut app))
    };
    assert_eq!(jugar(), jugar());
}

#[test]
fn en_pausa_no_pasa_el_tiempo() {
    let mut app = partida(3);
    app.update();
    fase(&mut app, Fase::Pausa);
    let antes = (marcador(&app), sitio::<Erizo>(&mut app));
    for _ in 0..300 {
        app.update();
    }
    assert_eq!(antes, (marcador(&app), sitio::<Erizo>(&mut app)));
    fase(&mut app, Fase::Jugando);
    assert_eq!(
        marcador(&app).vidas,
        antes.0.vidas,
        "seguir no es empezar de nuevo"
    );
}
