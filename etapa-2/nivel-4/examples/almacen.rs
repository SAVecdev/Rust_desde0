struct Producto {
    nombre: String,
    precio: u32,
    unidades: u32,
}

impl Producto {
    fn nuevo(nombre: &str, precio: u32) -> Self {
        Self {
            nombre: nombre.to_string(),
            precio,
            unidades: 0,
        }
    }

    fn valor(&self) -> u32 {
        self.precio * self.unidades
    }

    fn reponer(&mut self, cantidad: u32) {
        self.unidades += cantidad;
    }

    fn retirar(self) -> String {
        format!(
            "{} sale del catálogo con {} unidades",
            self.nombre, self.unidades
        )
    }
}

fn main() {
    let mut clavo = Producto::nuevo("Clavo", 5);
    clavo.reponer(100);
    clavo.reponer(20);
    println!("{} clavos valen {}", clavo.unidades, clavo.valor());
    println!("{}", clavo.retirar());
}
