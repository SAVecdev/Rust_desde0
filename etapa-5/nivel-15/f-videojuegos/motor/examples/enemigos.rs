//! Cien enemigos en nuestro ECS.
use motor::mundo::{Entidad, Mundo};
use motor::vector::{V2, v2};

struct Posicion(V2);
struct Velocidad(V2);
struct Persigue;
struct Vida(i32);

fn perseguir(mundo: &Mundo, meta: V2) {
    // Los que no tienen `Persigue` ni aparecen aquí.
    let mut rumbos = Vec::new();
    mundo.cada::<Posicion, Persigue>(|e, p, _| rumbos.push((e, (meta - p.0).unitario())));
    let mut i = 0;
    mundo.cada::<Velocidad, Persigue>(|_, v, _| {
        v.0 = rumbos[i].1 * 2.0;
        i += 1;
    });
}

fn mover(mundo: &Mundo, dt: f32) {
    mundo.cada::<Posicion, Velocidad>(|_, p, v| p.0 += v.0 * dt);
}

fn pinchar(mundo: &mut Mundo, meta: V2) {
    let mut caidos: Vec<Entidad> = Vec::new();
    mundo.cada::<Vida, Posicion>(|e, vida, p| {
        if (p.0 - meta).largo() < 1.0 {
            vida.0 -= 1;
            if vida.0 == 0 {
                caidos.push(e);
            }
        }
    });
    // Se quitan al final: mientras se recorre no se puede tocar la lista.
    for e in caidos {
        mundo.morir(e);
    }
}

fn main() {
    let mut mundo = Mundo::default();
    for i in 0..100 {
        let e = mundo.nacer();
        let angulo = i as f32 * 0.7;
        mundo.poner(e, Posicion(v2(5.0 + i as f32 * 0.2, 0.0).girado(angulo)));
        mundo.poner(e, Velocidad(v2(0.0, 1.0)));
        mundo.poner(e, Vida(1 + i % 3));
        if i % 4 != 0 {
            mundo.poner(e, Persigue); // uno de cada cuatro va a su aire
        }
    }
    for segundo in 0..=12 {
        if segundo % 3 == 0 {
            println!("segundo {segundo:>2}: quedan {}", mundo.cuantas());
        }
        for _ in 0..60 {
            perseguir(&mundo, V2::CERO);
            mover(&mundo, 1.0 / 60.0);
            pinchar(&mut mundo, V2::CERO);
        }
    }
}
