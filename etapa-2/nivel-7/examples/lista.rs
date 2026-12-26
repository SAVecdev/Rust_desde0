struct Nodo<T> {
    valor: T,
    siguiente: Option<Box<Nodo<T>>>,
}

pub struct Lista<T> {
    primero: Option<Box<Nodo<T>>>,
}

impl<T> Lista<T> {
    pub fn nueva() -> Self {
        Self { primero: None }
    }

    pub fn poner(&mut self, valor: T) {
        let siguiente = self.primero.take();
        self.primero = Some(Box::new(Nodo { valor, siguiente }));
    }

    pub fn quitar(&mut self) -> Option<T> {
        let nodo = self.primero.take()?;
        self.primero = nodo.siguiente;
        Some(nodo.valor)
    }

    pub fn iter(&self) -> impl Iterator<Item = &T> {
        std::iter::successors(self.primero.as_deref(), |n| n.siguiente.as_deref()).map(|n| &n.valor)
    }

    pub fn invertir(&mut self) {
        let mut hecha = None;
        let mut resto = self.primero.take();
        while let Some(mut nodo) = resto {
            resto = nodo.siguiente.take();
            nodo.siguiente = hecha;
            hecha = Some(nodo);
        }
        self.primero = hecha;
    }
}

impl<T> Drop for Lista<T> {
    fn drop(&mut self) {
        while self.quitar().is_some() {}
    }
}

fn main() {
    let mut l = Lista::nueva();
    for n in 1..=4 {
        l.poner(n);
    }
    println!("{:?}", l.iter().collect::<Vec<_>>());
    println!("{:?}", l.quitar());
    l.invertir();
    println!("{:?}", l.iter().collect::<Vec<_>>());
}
