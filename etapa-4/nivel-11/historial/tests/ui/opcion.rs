use historial::Resumir;

#[derive(Resumir)]
struct Lectura {
    #[resumir(saltar)]
    sensor: String,
    #[resumir(ignorar)]
    lugar: String,
    grados: f64,
}

fn main() {}
