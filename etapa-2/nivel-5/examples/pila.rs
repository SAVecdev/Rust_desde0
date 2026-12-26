#[derive(Debug)]
struct Pila<T> {
    elementos: Vec<T>,
}

impl<T> Pila<T> {
    fn nueva() -> Self {
        Self {
            elementos: Vec::new(),
        }
    }

    fn poner(&mut self, elemento: T) {
        self.elementos.push(elemento);
    }

    fn quitar(&mut self) -> Option<T> {
        self.elementos.pop()
    }

    fn cima(&self) -> Option<&T> {
        self.elementos.last()
    }
}

fn main() {
    let mut paginas = Pila::nueva();
    paginas.poner("inicio");
    paginas.poner("catálogo");
    paginas.poner("taladro");
    println!("Vuelvo de {:?}", paginas.quitar());
    println!("Ahora estoy en {:?}", paginas.cima());

    let mut platos: Pila<u32> = Pila::nueva();
    platos.poner(1);
    println!("{platos:?}");
}
