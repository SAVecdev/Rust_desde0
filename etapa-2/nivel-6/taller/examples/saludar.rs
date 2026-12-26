use clap::Parser;

/// Saluda a alguien.
#[derive(Parser)]
struct Opciones {
    /// A quién saludar
    nombre: String,

    /// Cuántas veces
    #[arg(short, long, default_value_t = 1, value_parser = clap::value_parser!(u8).range(1..=5))]
    veces: u8,

    /// Hablar más alto
    #[arg(long)]
    grito: bool,
}

fn main() {
    let o = Opciones::parse();
    let mut saludo = format!("Hola, {}", o.nombre);
    if o.grito {
        saludo = saludo.to_uppercase();
    }
    for _ in 0..o.veces {
        println!("{saludo}");
    }
}
