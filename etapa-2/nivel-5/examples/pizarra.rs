use std::cell::RefCell;
use std::rc::Rc;

struct Mostrador {
    nombre: &'static str,
    registro: Rc<RefCell<Vec<String>>>,
}

impl Mostrador {
    fn atender(&self, cliente: &str) {
        self.registro
            .borrow_mut()
            .push(format!("{}: {cliente}", self.nombre));
    }
}

fn main() {
    let registro = Rc::new(RefCell::new(Vec::new()));
    let norte = Mostrador {
        nombre: "norte",
        registro: Rc::clone(&registro),
    };
    let sur = Mostrador {
        nombre: "sur",
        registro: Rc::clone(&registro),
    };
    norte.atender("Ana");
    sur.atender("Luis");
    norte.atender("Eva");
    println!("{:?}", registro.borrow());
}
