fn dias(paquetes: &[u32], capacidad: u32) -> u32 {
    let (mut dias, mut carga) = (1, 0);
    for &p in paquetes {
        if carga + p > capacidad {
            dias += 1;
            carga = 0;
        }
        carga += p;
    }
    dias
}

fn capacidad_minima(paquetes: &[u32], plazo: u32) -> Option<u32> {
    if plazo == 0 {
        return None;
    }
    let mut no_vale = paquetes.iter().max()? - 1; // ni cabe el mayor
    let mut vale = paquetes.iter().sum(); // todo en un día
    // Invariante: `no_vale` no vale y `vale` sí.
    while vale - no_vale > 1 {
        let medio = no_vale + (vale - no_vale) / 2;
        if dias(paquetes, medio) <= plazo {
            vale = medio;
        } else {
            no_vale = medio;
        }
    }
    Some(vale)
}

fn main() {
    let paquetes = [3, 2, 2, 4, 1, 4];
    println!("{:?}", capacidad_minima(&paquetes, 3));
    println!("{}", dias(&paquetes, 6));
}
