use std::cell::RefCell;
use std::rc::{Rc, Weak};

struct Categoria {
    nombre: String,
    padre: RefCell<Weak<Categoria>>,
    hijas: RefCell<Vec<Rc<Categoria>>>,
}

impl Categoria {
    fn nueva(nombre: &str) -> Rc<Self> {
        Rc::new(Self {
            nombre: nombre.to_string(),
            padre: RefCell::new(Weak::new()),
            hijas: RefCell::new(Vec::new()),
        })
    }

    fn adoptar(padre: &Rc<Self>, hija: Rc<Self>) {
        *hija.padre.borrow_mut() = Rc::downgrade(padre);
        padre.hijas.borrow_mut().push(hija);
    }

    fn ruta(&self) -> String {
        match self.padre.borrow().upgrade() {
            Some(padre) => format!("{} > {}", padre.ruta(), self.nombre),
            None => self.nombre.clone(),
        }
    }
}

fn main() {
    let tienda = Categoria::nueva("Tienda");
    let electricas = Categoria::nueva("Eléctricas");
    let taladros = Categoria::nueva("Taladros");
    Categoria::adoptar(&tienda, Rc::clone(&electricas));
    Categoria::adoptar(&electricas, Rc::clone(&taladros));
    println!("{}", taladros.ruta());
    println!("{} hija", tienda.hijas.borrow().len());
    drop(tienda);
    println!("{}", taladros.ruta());
}
