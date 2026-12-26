trait Canal {
    fn enviar(&self, texto: &str) -> Result<(), String>;

    fn nombre(&self) -> String;
}

struct Correo {
    direccion: String,
}

struct Movil {
    numero: u32,
    limite: usize,
}

impl Canal for Correo {
    fn enviar(&self, texto: &str) -> Result<(), String> {
        println!("  a {}: {texto}", self.direccion);
        Ok(())
    }

    fn nombre(&self) -> String {
        String::from("correo")
    }
}

impl Canal for Movil {
    fn enviar(&self, texto: &str) -> Result<(), String> {
        let n = texto.chars().count();
        if n > self.limite {
            return Err(format!("{n} caracteres y caben {}", self.limite));
        }
        println!("  al {}: {texto}", self.numero);
        Ok(())
    }

    fn nombre(&self) -> String {
        format!("móvil {}", self.numero)
    }
}

fn avisar(canales: &[Box<dyn Canal>], texto: &str) {
    for canal in canales {
        if let Err(motivo) = canal.enviar(texto) {
            println!("  falló {}: {motivo}", canal.nombre());
        }
    }
}

fn main() {
    let canales: Vec<Box<dyn Canal>> = vec![
        Box::new(Correo {
            direccion: String::from("ana@casa.es"),
        }),
        Box::new(Movil {
            numero: 555_0102,
            limite: 20,
        }),
    ];
    avisar(&canales, "Tu pedido ha llegado");
    avisar(&canales, "Mañana cerramos por inventario");
}
