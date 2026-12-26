//! Lo que se ve y se toca: ventana, teclas, colores y el récord en disco.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use bevy::prelude::*;
use juego::{Ardilla, Erizo, Fase, MITAD, Mando, Marcador, Nuez, Reglas, Suceso};
use std::path::PathBuf;

const HIERBA: Color = Color::srgb(0.16, 0.24, 0.14);

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Hora de merendar".into(),
                resolution: (900, 640).into(),
                ..default()
            }),
            ..default()
        }))
        .add_plugins(Reglas)
        .insert_resource(ClearColor(Color::srgb(0.08, 0.12, 0.08)))
        .add_systems(Startup, preparar)
        .add_systems(
            Update,
            (teclas, vestir, parpadear, marcador, chispas, apagar_chispas),
        )
        .add_systems(OnEnter(Fase::Menu), |c: Commands| cartel(c, Fase::Menu))
        .add_systems(OnEnter(Fase::Pausa), |c: Commands| cartel(c, Fase::Pausa))
        .add_systems(
            OnEnter(Fase::Fin),
            (|c: Commands| cartel(c, Fase::Fin), guardar_record),
        )
        .run();
}

#[derive(Component)]
struct TextoMarcador;

/// Una chispa que se apaga. Guarda cuánto le queda y hacia dónde va.
#[derive(Component)]
struct Chispa(f32, Vec2);

fn preparar(mut ordenes: Commands, mut marcador: ResMut<Marcador>) {
    ordenes.spawn(Camera2d);
    ordenes.spawn((
        Sprite::from_color(HIERBA, MITAD * 2.0),
        Transform::from_xyz(0.0, 0.0, -10.0),
    ));
    ordenes.spawn((
        TextoMarcador,
        Text::default(),
        Node {
            position_type: PositionType::Absolute,
            top: px(12),
            left: px(50),
            ..default()
        },
    ));
    // Si no existe o está estropeado, empezamos de cero. No es motivo para no jugar.
    let guardado = ruta_del_record().and_then(|r| std::fs::read_to_string(r).ok());
    marcador.record = guardado.and_then(|t| t.trim().parse().ok()).unwrap_or(0);
}

fn teclas(
    teclado: Res<ButtonInput<KeyCode>>,
    fase: Res<State<Fase>>,
    mut siguiente: ResMut<NextState<Fase>>,
    mut mando: ResMut<Mando>,
) {
    let eje = |menos: [KeyCode; 2], mas: [KeyCode; 2]| {
        f32::from(teclado.any_pressed(mas)) - f32::from(teclado.any_pressed(menos))
    };
    mando.0 = Vec2::new(
        eje(
            [KeyCode::ArrowLeft, KeyCode::KeyA],
            [KeyCode::ArrowRight, KeyCode::KeyD],
        ),
        eje(
            [KeyCode::ArrowDown, KeyCode::KeyS],
            [KeyCode::ArrowUp, KeyCode::KeyW],
        ),
    );
    if teclado.just_pressed(KeyCode::Space) {
        siguiente.set(match fase.get() {
            Fase::Jugando => Fase::Pausa,
            Fase::Menu | Fase::Pausa | Fase::Fin => Fase::Jugando,
        });
    }
}

/// Las reglas crean cosas invisibles. Aquí se les da aspecto, según lo que sean.
fn vestir(
    mut ordenes: Commands,
    nuevas: Query<(Entity, Has<Ardilla>, Has<Erizo>), (Added<juego::Radio>, Without<Sprite>)>,
) {
    for (e, ardilla, erizo) in &nuevas {
        let (color, lado) = match (ardilla, erizo) {
            (true, _) => (Color::srgb(0.93, 0.49, 0.2), 30.0),
            (_, true) => (Color::srgb(0.62, 0.45, 0.75), 26.0),
            _ => (Color::srgb(0.85, 0.72, 0.45), 16.0),
        };
        ordenes
            .entity(e)
            .insert(Sprite::from_color(color, Vec2::splat(lado)));
    }
}

fn parpadear(
    ardilla: Single<(&Ardilla, &mut Sprite)>,
    mut nueces: Query<&mut Transform, With<Nuez>>,
    tiempo: Res<Time>,
) {
    let (ardilla, mut sprite) = ardilla.into_inner();
    let se_ve = ardilla.tregua <= 0.0 || (ardilla.tregua * 10.0) as i32 % 2 == 0;
    sprite.color.set_alpha(if se_ve { 1.0 } else { 0.3 });
    for mut t in &mut nueces {
        t.rotation = Quat::from_rotation_z(tiempo.elapsed_secs());
    }
}

fn marcador(m: Res<Marcador>, mut texto: Single<&mut Text, With<TextoMarcador>>) {
    if m.is_changed() {
        texto.0 = format!(
            "Nueces {}   Vidas {}   Tiempo {:.0}   Nivel {}   Mejor {}",
            m.puntos,
            m.vidas,
            m.quedan.ceil(),
            m.nivel,
            m.record
        );
    }
}

/// Sin tildes: la letra que trae Bevy solo tiene los signos del inglés.
fn cartel(mut ordenes: Commands, fase: Fase) {
    let texto = match fase {
        Fase::Menu => {
            "HORA DE MERENDAR\n\nFlechas o WASD para correr\nCoge nueces y evita a los erizos\n\nEspacio para empezar"
        }
        Fase::Pausa => "PAUSA\n\nEspacio para seguir",
        _ => "FIN DE LA MERIENDA\n\nEspacio para otra partida",
    };
    ordenes.spawn((
        DespawnOnExit(fase), // el cartel se quita solo al cambiar de fase
        Text2d::new(texto),
        TextLayout::justify(Justify::Center),
        Transform::from_xyz(0.0, 40.0, 10.0),
    ));
}

fn chispas(mut ordenes: Commands, mut sucesos: MessageReader<Suceso>) {
    for s in sucesos.read() {
        let (donde, color) = match s {
            Suceso::Recogida(p) => (p, Color::srgb(1.0, 0.9, 0.5)),
            Suceso::Golpe(p) => (p, Color::srgb(0.9, 0.2, 0.25)),
        };
        for i in 0..10 {
            let rumbo = Vec2::from_angle(i as f32 * 0.628);
            ordenes.spawn((
                Chispa(0.4, rumbo * 140.0),
                Sprite::from_color(color, Vec2::splat(5.0)),
                Transform::from_translation(donde.extend(5.0)),
            ));
        }
    }
}

fn apagar_chispas(
    mut ordenes: Commands,
    tiempo: Res<Time>,
    mut chispas: Query<(Entity, &mut Chispa, &mut Transform, &mut Sprite)>,
) {
    for (e, mut c, mut t, mut s) in &mut chispas {
        c.0 -= tiempo.delta_secs();
        t.translation += (c.1 * tiempo.delta_secs()).extend(0.0);
        s.color.set_alpha((c.0 / 0.4).max(0.0));
        if c.0 <= 0.0 {
            ordenes.entity(e).despawn();
        }
    }
}

/// En la carpeta de datos de cada persona, no junto al programa.
fn ruta_del_record() -> Option<PathBuf> {
    let base = std::env::var_os("APPDATA").map(PathBuf::from);
    let base = base.or_else(|| Some(std::env::home_dir()?.join(".local").join("share")));
    Some(base?.join("hora-de-merendar").join("record.txt"))
}

fn guardar_record(m: Res<Marcador>) {
    let Some(ruta) = ruta_del_record() else {
        return;
    };
    let guardar = || {
        if let Some(carpeta) = ruta.parent() {
            std::fs::create_dir_all(carpeta)?;
        }
        std::fs::write(&ruta, m.record.to_string())
    };
    if let Err(e) = guardar() {
        warn!("no se pudo guardar el récord: {e}");
    }
}
