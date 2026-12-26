use std::sync::Mutex;
use std::thread;

struct Cuenta {
    numero: u32,
    saldo: Mutex<i64>,
}

fn transferir(de: &Cuenta, a: &Cuenta, importe: i64) {
    if de.numero == a.numero {
        return;
    }
    let (primera, segunda) = if de.numero < a.numero {
        (de, a)
    } else {
        (a, de)
    };
    let mut uno = primera.saldo.lock().unwrap();
    let mut dos = segunda.saldo.lock().unwrap();
    let (origen, destino) = if de.numero < a.numero {
        (&mut *uno, &mut *dos)
    } else {
        (&mut *dos, &mut *uno)
    };
    if *origen >= importe {
        *origen -= importe;
        *destino += importe;
    }
}

fn main() {
    let ana = Cuenta {
        numero: 1,
        saldo: Mutex::new(100),
    };
    let luis = Cuenta {
        numero: 2,
        saldo: Mutex::new(100),
    };
    thread::scope(|s| {
        s.spawn(|| (0..10_000).for_each(|_| transferir(&ana, &luis, 7)));
        s.spawn(|| (0..10_000).for_each(|_| transferir(&luis, &ana, 5)));
    });
    let (a, l) = (*ana.saldo.lock().unwrap(), *luis.saldo.lock().unwrap());
    println!("Juntos tienen {}", a + l);
    println!("¿Alguno en rojo? {}", a < 0 || l < 0);
}
