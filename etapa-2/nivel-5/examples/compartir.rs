use std::rc::Rc;

struct Tarifa {
    nombre: String,
    centimos: u32,
}

impl Drop for Tarifa {
    fn drop(&mut self) {
        println!("Se libera la tarifa {}", self.nombre);
    }
}

struct Cliente {
    nombre: &'static str,
    tarifa: Rc<Tarifa>,
}

fn main() {
    let basica = Rc::new(Tarifa {
        nombre: String::from("básica"),
        centimos: 900,
    });
    let ana = Cliente {
        nombre: "Ana",
        tarifa: Rc::clone(&basica),
    };
    let luis = Cliente {
        nombre: "Luis",
        tarifa: Rc::clone(&basica),
    };
    println!("{} dueños", Rc::strong_count(&basica));
    drop(basica);
    println!("{} paga {}", ana.nombre, ana.tarifa.centimos);
    drop(ana);
    println!(
        "Queda {} con {} dueño",
        luis.nombre,
        Rc::strong_count(&luis.tarifa)
    );
    drop(luis);
    println!("Fin");
}
