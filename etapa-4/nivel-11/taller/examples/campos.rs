use taller_macros::Campos;

#[derive(Campos)]
#[allow(dead_code)]
struct Lectura<'a> {
    sensor: &'a str,
    grados: f64,
    humedad: u8,
}

fn main() {
    println!("{}", Lectura::CAMPOS.join(";"));
}
