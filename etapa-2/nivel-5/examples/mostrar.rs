trait EnLinea {
    fn linea(&self) -> String;

    fn destacada(&self) -> String {
        format!("*** {} ***", self.linea())
    }
}

struct Producto {
    nombre: String,
    precio: u32,
}

struct Cliente {
    nombre: String,
}

struct Aviso(&'static str);

impl EnLinea for Producto {
    fn linea(&self) -> String {
        format!("{} ({} céntimos)", self.nombre, self.precio)
    }
}

impl EnLinea for Cliente {
    fn linea(&self) -> String {
        self.nombre.clone()
    }
}

impl EnLinea for Aviso {
    fn linea(&self) -> String {
        self.0.to_string()
    }

    fn destacada(&self) -> String {
        self.0.to_uppercase()
    }
}

fn mostrar(cosa: &impl EnLinea) {
    println!("{}", cosa.linea());
}

fn main() {
    let clavo = Producto {
        nombre: String::from("Clavo"),
        precio: 5,
    };
    let ana = Cliente {
        nombre: String::from("Ana"),
    };
    mostrar(&clavo);
    mostrar(&ana);
    println!("{}", ana.destacada());
    println!("{}", Aviso("cerramos en diez minutos").destacada());
}
