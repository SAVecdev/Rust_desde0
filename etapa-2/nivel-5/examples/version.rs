#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct Version {
    mayor: u32,
    menor: u32,
    parche: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Prioridad {
    Baja,
    Normal,
    Urgente,
}

fn main() {
    let mut versiones = vec![
        Version {
            mayor: 1,
            menor: 10,
            parche: 0,
        },
        Version {
            mayor: 1,
            menor: 9,
            parche: 5,
        },
        Version {
            mayor: 0,
            menor: 99,
            parche: 9,
        },
    ];
    versiones.sort();
    for v in &versiones {
        println!("{}.{}.{}", v.mayor, v.menor, v.parche);
    }
    println!("{}", Prioridad::Urgente > Prioridad::Normal);
    println!("{:?}", [Prioridad::Baja, Prioridad::Normal].iter().max());
}
