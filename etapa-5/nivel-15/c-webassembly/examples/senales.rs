use std::cell::RefCell;
use std::rc::Rc;

type Efecto = Rc<dyn Fn()>;

thread_local! {
    /// El efecto que se está ejecutando ahora mismo, si hay alguno.
    static ACTUAL: RefCell<Option<Efecto>> = const { RefCell::new(None) };
}

struct Senal<T> {
    valor: RefCell<T>,
    interesados: RefCell<Vec<Efecto>>,
}

impl<T: Clone> Senal<T> {
    fn nueva(valor: T) -> Rc<Self> {
        Rc::new(Self {
            valor: RefCell::new(valor),
            interesados: RefCell::default(),
        })
    }

    /// Lee el valor y apunta a quien pregunta.
    fn leer(&self) -> T {
        if let Some(efecto) = ACTUAL.with_borrow(Clone::clone) {
            let mut lista = self.interesados.borrow_mut();
            if !lista.iter().any(|e| Rc::ptr_eq(e, &efecto)) {
                lista.push(efecto);
            }
        }
        self.valor.borrow().clone()
    }

    /// Cambia el valor y vuelve a ejecutar a los interesados.
    fn poner(&self, valor: T) {
        *self.valor.borrow_mut() = valor;
        // Se apuntarán otra vez al leer.
        for efecto in self.interesados.take() {
            ejecutar(efecto);
        }
    }
}

fn ejecutar(efecto: Efecto) {
    let anterior = ACTUAL.replace(Some(Rc::clone(&efecto)));
    efecto();
    ACTUAL.set(anterior);
}

fn main() {
    let faltan = Senal::nueva(3);
    let nombre = Senal::nueva("Ana".to_string());

    let f = Rc::clone(&faltan);
    ejecutar(Rc::new(move || println!("  párrafo: Faltan {}", f.leer())));
    let n = Rc::clone(&nombre);
    ejecutar(Rc::new(move || println!("  título: Lista de {}", n.leer())));

    println!("compro la leche");
    faltan.poner(2);
    println!("cambia el nombre");
    nombre.poner("Luis".to_string());
}
