#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Id(usize);

struct Categoria {
    nombre: String,
    padre: Option<Id>,
    hijas: Vec<Id>,
}

#[derive(Default)]
struct Catalogo {
    todas: Vec<Categoria>,
}

impl Catalogo {
    fn nueva(&mut self, nombre: &str, padre: Option<Id>) -> Id {
        let id = Id(self.todas.len());
        self.todas.push(Categoria {
            nombre: nombre.to_string(),
            padre,
            hijas: Vec::new(),
        });
        if let Some(Id(p)) = padre {
            self.todas[p].hijas.push(id);
        }
        id
    }

    fn camino(&self, id: Id) -> String {
        let mut nombres: Vec<&str> = std::iter::successors(Some(id), |i| self.todas[i.0].padre)
            .map(|i| self.todas[i.0].nombre.as_str())
            .collect();
        nombres.reverse();
        nombres.join(" / ")
    }
}

fn main() {
    let mut c = Catalogo::default();
    let hogar = c.nueva("Hogar", None);
    let cocina = c.nueva("Cocina", Some(hogar));
    let cuchillos = c.nueva("Cuchillos", Some(cocina));
    println!("{}", c.camino(cuchillos));

    c.todas[cocina.0].nombre = String::from("Cocina y mesa");
    println!("{}", c.camino(cuchillos));
    println!("{:?}", c.todas[hogar.0].hijas);
}
