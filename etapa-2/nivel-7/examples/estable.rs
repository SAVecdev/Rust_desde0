#[derive(Debug)]
struct Persona {
    nombre: &'static str,
    edad: u32,
}

fn main() {
    let mut v = vec![
        Persona {
            nombre: "Ada",
            edad: 40,
        },
        Persona {
            nombre: "Bruno",
            edad: 25,
        },
        Persona {
            nombre: "Carla",
            edad: 40,
        },
        Persona {
            nombre: "Dani",
            edad: 25,
        },
    ];
    v.sort_by_key(|p| p.edad);
    for p in &v {
        println!("{} {}", p.edad, p.nombre);
    }
}
