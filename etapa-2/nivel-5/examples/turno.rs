struct Turno {
    nombre: &'static str,
}

impl Drop for Turno {
    fn drop(&mut self) {
        println!("  cierra {}", self.nombre);
    }
}

fn main() {
    let _puerta = Turno {
        nombre: "la puerta",
    };
    let caja = Turno { nombre: "la caja" };
    {
        let _luz = Turno {
            nombre: "la luz del almacén",
        };
        println!("En el almacén");
    }
    drop(caja);
    println!("Fin de la jornada");
}
