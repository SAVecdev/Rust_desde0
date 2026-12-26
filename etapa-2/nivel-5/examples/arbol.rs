#[derive(Debug)]
struct Nodo {
    valor: i32,
    izquierda: Option<Box<Nodo>>,
    derecha: Option<Box<Nodo>>,
}

impl Nodo {
    fn nuevo(valor: i32) -> Self {
        Self {
            valor,
            izquierda: None,
            derecha: None,
        }
    }

    fn insertar(&mut self, valor: i32) {
        let hijo = if valor < self.valor {
            &mut self.izquierda
        } else {
            &mut self.derecha
        };
        match hijo {
            Some(nodo) => nodo.insertar(valor),
            None => *hijo = Some(Box::new(Nodo::nuevo(valor))),
        }
    }

    fn en_orden(&self, salida: &mut Vec<i32>) {
        if let Some(n) = &self.izquierda {
            n.en_orden(salida);
        }
        salida.push(self.valor);
        if let Some(n) = &self.derecha {
            n.en_orden(salida);
        }
    }
}

fn main() {
    let mut raiz = Nodo::nuevo(50);
    for v in [30, 70, 60, 10] {
        raiz.insertar(v);
    }
    let mut lista = Vec::new();
    raiz.en_orden(&mut lista);
    println!("{lista:?}");
}
