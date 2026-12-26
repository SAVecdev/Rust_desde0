//! Los mismos cien enemigos, ahora con el ECS de Bevy y sin ventana.
use bevy::prelude::*;

#[derive(Component)]
struct Posicion(Vec2);
#[derive(Component)]
struct Velocidad(Vec2);
#[derive(Component)]
struct Persigue;
#[derive(Component)]
struct Vida(i32);

fn nacer(mut ordenes: Commands) {
    for i in 0..100 {
        let sitio = Vec2::from_angle(i as f32 * 0.7) * (5.0 + i as f32 * 0.2);
        let mut e = ordenes.spawn((Posicion(sitio), Velocidad(Vec2::Y), Vida(1 + i % 3)));
        if i % 4 != 0 {
            e.insert(Persigue);
        }
    }
}

fn perseguir(mut enemigos: Query<(&mut Velocidad, &Posicion), With<Persigue>>) {
    for (mut v, p) in &mut enemigos {
        v.0 = (-p.0).normalize_or_zero() * 2.0;
    }
}

fn mover(mut cosas: Query<(&mut Posicion, &Velocidad)>) {
    for (mut p, v) in &mut cosas {
        p.0 += v.0 / 60.0;
    }
}

fn pinchar(mut ordenes: Commands, mut enemigos: Query<(Entity, &mut Vida, &Posicion)>) {
    for (e, mut vida, p) in &mut enemigos {
        if p.0.length() < 1.0 {
            vida.0 -= 1;
            if vida.0 == 0 {
                ordenes.entity(e).despawn(); // se apunta, y se hará después
            }
        }
    }
}

fn main() {
    let mut app = App::new();
    app.add_systems(Startup, nacer)
        .add_systems(Update, (perseguir, mover, pinchar).chain());
    for segundo in 0..=12 {
        if segundo == 0 {
            app.finish();
        }
        for _ in 0..60 {
            app.update();
        }
        if segundo % 3 == 2 {
            let mundo = app.world_mut();
            let quedan = mundo.query::<&Vida>().iter(mundo).count();
            println!("segundo {:>2}: quedan {quedan}", segundo + 1);
        }
    }
}
