//! Las reglas del juego. No saben nada de ventanas, colores ni teclas.
use bevy::prelude::*;

/// El huerto mide esto, en puntos, con el centro en (0, 0).
pub const MITAD: Vec2 = Vec2::new(400.0, 260.0);
const SEGUNDOS: f32 = 45.0;
const RAPIDEZ: f32 = 260.0;
const TREGUA: f32 = 1.5;

#[derive(States, Default, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Fase {
    #[default]
    Menu,
    Jugando,
    Pausa,
    Fin,
}

/// Lo que quiere quien juega. Lo rellena el teclado, una prueba o un robot.
#[derive(Resource, Default)]
pub struct Mando(pub Vec2);

#[derive(Resource, Default, Debug, Clone, PartialEq)]
pub struct Marcador {
    pub puntos: u32,
    pub record: u32,
    pub vidas: u32,
    pub nivel: u32,
    pub quedan: f32,
}

/// Lo que ha pasado, para que otros pongan sonido, luces o temblores.
#[derive(Message, Debug, Clone, Copy, PartialEq)]
pub enum Suceso {
    Recogida(Vec2),
    Golpe(Vec2),
}

#[derive(Component, Default)]
pub struct Ardilla {
    /// Segundos durante los que nada le hace daño.
    pub tregua: f32,
}
#[derive(Component)]
pub struct Nuez;
#[derive(Component)]
pub struct Erizo;
#[derive(Component)]
pub struct Velocidad(pub Vec2);
#[derive(Component)]
pub struct Radio(pub f32);

/// Azar que se puede repetir: con la misma semilla, la misma partida.
#[derive(Resource)]
pub struct Azar(pub u64);

impl Azar {
    fn fraccion(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 40) as f32 / (1u32 << 24) as f32
    }

    /// Un sitio dentro del huerto, y lejos de `evitar`.
    fn sitio(&mut self, evitar: Vec2) -> Vec2 {
        let mut p = Vec2::ZERO;
        for _ in 0..20 {
            let f = Vec2::new(self.fraccion(), self.fraccion());
            p = (f * 2.0 - 1.0) * (MITAD - 20.0);
            if p.distance(evitar) > 150.0 {
                break;
            }
        }
        p
    }
}

/// Las reglas, listas para añadirlas a cualquier aplicación de Bevy.
pub struct Reglas;

impl Plugin for Reglas {
    fn build(&self, app: &mut App) {
        app.init_state::<Fase>()
            .init_resource::<Mando>()
            .init_resource::<Marcador>()
            .insert_resource(Azar(0x5eed))
            .insert_resource(Time::<Fixed>::from_hz(60.0))
            .add_message::<Suceso>()
            .add_systems(
                OnTransition {
                    exited: Fase::Menu,
                    entered: Fase::Jugando,
                },
                empezar,
            )
            .add_systems(
                OnTransition {
                    exited: Fase::Fin,
                    entered: Fase::Jugando,
                },
                empezar,
            )
            .add_systems(
                FixedUpdate,
                (correr, mover, rebotar, recoger, pinchar, cronometrar)
                    .chain() // en este orden, siempre
                    .run_if(in_state(Fase::Jugando)),
            );
    }
}

fn empezar(
    mut ordenes: Commands,
    viejas: Query<Entity, With<Radio>>,
    mut marcador: ResMut<Marcador>,
    mut azar: ResMut<Azar>,
) {
    for e in &viejas {
        ordenes.entity(e).despawn();
    }
    *marcador = Marcador {
        record: marcador.record,
        vidas: 3,
        nivel: 1,
        quedan: SEGUNDOS,
        puntos: 0,
    };
    ordenes.spawn((
        Ardilla { tregua: TREGUA },
        Transform::default(),
        Velocidad(Vec2::ZERO),
        Radio(16.0),
    ));
    for _ in 0..3 {
        plantar(&mut ordenes, azar.sitio(Vec2::ZERO));
    }
    soltar_erizo(&mut ordenes, &mut azar, Vec2::ZERO);
}

fn plantar(ordenes: &mut Commands, sitio: Vec2) {
    ordenes.spawn((
        Nuez,
        Transform::from_translation(sitio.extend(0.0)),
        Radio(10.0),
    ));
}

fn soltar_erizo(ordenes: &mut Commands, azar: &mut Azar, lejos_de: Vec2) {
    let sitio = azar.sitio(lejos_de);
    let rumbo = Vec2::from_angle(azar.fraccion() * std::f32::consts::TAU);
    ordenes.spawn((
        Erizo,
        Transform::from_translation(sitio.extend(0.0)),
        Velocidad(rumbo * (110.0 + 60.0 * azar.fraccion())),
        Radio(14.0),
    ));
}

fn correr(mando: Res<Mando>, tiempo: Res<Time>, ardilla: Single<(&mut Velocidad, &mut Ardilla)>) {
    let (mut velocidad, mut ardilla) = ardilla.into_inner();
    // Recortar a 1: en diagonal no se corre más.
    let quiere = mando.0.clamp_length_max(1.0) * RAPIDEZ;
    velocidad.0 = velocidad.0.lerp(quiere, 0.3);
    ardilla.tregua -= tiempo.delta_secs();
}

fn mover(tiempo: Res<Time>, mut cosas: Query<(&mut Transform, &Velocidad)>) {
    for (mut t, v) in &mut cosas {
        t.translation += (v.0 * tiempo.delta_secs()).extend(0.0);
    }
}

fn rebotar(mut cosas: Query<(&mut Transform, &mut Velocidad, &Radio, Has<Erizo>)>) {
    for (mut t, mut v, radio, es_erizo) in &mut cosas {
        let tope = MITAD - radio.0;
        let p = t.translation.truncate();
        let dentro = p.clamp(-tope, tope);
        if dentro != p {
            t.translation = dentro.extend(t.translation.z);
            if es_erizo {
                // Se da la vuelta en el eje en el que se ha salido.
                let hacia_dentro = (dentro - p).signum();
                if dentro.x != p.x {
                    v.0.x = v.0.x.abs() * hacia_dentro.x;
                }
                if dentro.y != p.y {
                    v.0.y = v.0.y.abs() * hacia_dentro.y;
                }
            }
        }
    }
}

fn se_tocan(a: (&Transform, &Radio), b: (&Transform, &Radio)) -> bool {
    let suma = a.1.0 + b.1.0;
    let distancia =
        a.0.translation
            .truncate()
            .distance_squared(b.0.translation.truncate());
    distancia < suma * suma
}

fn recoger(
    mut ordenes: Commands,
    ardilla: Single<(&Transform, &Radio), With<Ardilla>>,
    nueces: Query<(Entity, &Transform, &Radio), With<Nuez>>,
    mut marcador: ResMut<Marcador>,
    mut azar: ResMut<Azar>,
    mut sucesos: MessageWriter<Suceso>,
) {
    let ardilla = ardilla.into_inner();
    let aqui = ardilla.0.translation.truncate();
    for (e, t, r) in &nueces {
        if !se_tocan(ardilla, (t, r)) {
            continue;
        }
        ordenes.entity(e).despawn();
        marcador.puntos += 1;
        marcador.quedan += 1.0;
        sucesos.write(Suceso::Recogida(t.translation.truncate()));
        plantar(&mut ordenes, azar.sitio(aqui));
        // Cada cinco nueces, un erizo más.
        if marcador.puntos.is_multiple_of(5) {
            marcador.nivel += 1;
            soltar_erizo(&mut ordenes, &mut azar, aqui);
        }
    }
}

fn pinchar(
    ardilla: Single<(&Transform, &Radio, &mut Ardilla)>,
    erizos: Query<(&Transform, &Radio), With<Erizo>>,
    mut marcador: ResMut<Marcador>,
    mut sucesos: MessageWriter<Suceso>,
) {
    let (t, r, mut ardilla) = ardilla.into_inner();
    if ardilla.tregua <= 0.0 && erizos.iter().any(|e| se_tocan((t, r), e)) {
        ardilla.tregua = TREGUA;
        marcador.vidas = marcador.vidas.saturating_sub(1);
        sucesos.write(Suceso::Golpe(t.translation.truncate()));
    }
}

fn cronometrar(
    tiempo: Res<Time>,
    mut marcador: ResMut<Marcador>,
    mut fase: ResMut<NextState<Fase>>,
) {
    marcador.quedan = (marcador.quedan - tiempo.delta_secs()).max(0.0);
    if marcador.quedan == 0.0 || marcador.vidas == 0 {
        marcador.record = marcador.record.max(marcador.puntos);
        fase.set(Fase::Fin);
    }
}
