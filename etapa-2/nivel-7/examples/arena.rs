#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Llave {
    hueco: usize,
    generacion: u32,
}

struct Hueco<T> {
    generacion: u32,
    valor: Option<T>,
}

pub struct Arena<T> {
    huecos: Vec<Hueco<T>>,
    libres: Vec<usize>,
}

impl<T> Arena<T> {
    pub fn nueva() -> Self {
        Self {
            huecos: Vec::new(),
            libres: Vec::new(),
        }
    }

    pub fn meter(&mut self, valor: T) -> Llave {
        let hueco = self.libres.pop().unwrap_or_else(|| {
            self.huecos.push(Hueco {
                generacion: 0,
                valor: None,
            });
            self.huecos.len() - 1
        });
        self.huecos[hueco].valor = Some(valor);
        Llave {
            hueco,
            generacion: self.huecos[hueco].generacion,
        }
    }

    pub fn ver(&self, llave: Llave) -> Option<&T> {
        let h = self.huecos.get(llave.hueco)?;
        h.valor
            .as_ref()
            .filter(|_| h.generacion == llave.generacion)
    }

    pub fn sacar(&mut self, llave: Llave) -> Option<T> {
        self.ver(llave)?;
        let h = &mut self.huecos[llave.hueco];
        h.generacion += 1; // las llaves viejas dejan de valer
        self.libres.push(llave.hueco);
        h.valor.take()
    }
}

fn main() {
    let mut a = Arena::nueva();
    let ana = a.meter("Ana");
    let bruno = a.meter("Bruno");
    a.sacar(ana);
    let dora = a.meter("Dora");
    println!("{ana:?}\n{dora:?}");
    println!("{:?} {:?} {:?}", a.ver(ana), a.ver(bruno), a.ver(dora));
}
