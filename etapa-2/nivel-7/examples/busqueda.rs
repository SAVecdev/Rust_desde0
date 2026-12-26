#[derive(Default)]
pub struct Arbol {
    raiz: Option<Box<Nodo>>,
}

struct Nodo {
    valor: i32,
    menores: Option<Box<Nodo>>,
    mayores: Option<Box<Nodo>>,
}

impl Arbol {
    /// Devuelve `false` si ya estaba.
    pub fn insertar(&mut self, valor: i32) -> bool {
        let mut hueco = &mut self.raiz;
        while let Some(nodo) = hueco {
            hueco = match valor.cmp(&nodo.valor) {
                std::cmp::Ordering::Less => &mut nodo.menores,
                std::cmp::Ordering::Greater => &mut nodo.mayores,
                std::cmp::Ordering::Equal => return false,
            };
        }
        *hueco = Some(Box::new(Nodo {
            valor,
            menores: None,
            mayores: None,
        }));
        true
    }

    /// Dice si está y cuántos nodos ha mirado.
    pub fn buscar(&self, valor: i32) -> (bool, usize) {
        let (mut actual, mut mirados) = (&self.raiz, 0);
        while let Some(nodo) = actual {
            mirados += 1;
            if valor == nodo.valor {
                return (true, mirados);
            }
            actual = if valor < nodo.valor {
                &nodo.menores
            } else {
                &nodo.mayores
            };
        }
        (false, mirados)
    }

    pub fn en_orden(&self) -> Vec<i32> {
        fn visitar(nodo: &Option<Box<Nodo>>, salida: &mut Vec<i32>) {
            if let Some(n) = nodo {
                visitar(&n.menores, salida);
                salida.push(n.valor);
                visitar(&n.mayores, salida);
            }
        }
        let mut salida = Vec::new();
        visitar(&self.raiz, &mut salida);
        salida
    }
}

fn altura(nodo: &Option<Box<Nodo>>) -> usize {
    nodo.as_ref()
        .map_or(0, |n| 1 + altura(&n.menores).max(altura(&n.mayores)))
}

fn main() {
    let mut a = Arbol::default();
    for n in [50, 30, 80, 20, 40, 90, 30] {
        a.insertar(n);
    }
    println!("{:?}", a.en_orden());
    println!("{:?} {:?}", a.buscar(40), a.buscar(85));
    println!("altura {}", altura(&a.raiz));
}
