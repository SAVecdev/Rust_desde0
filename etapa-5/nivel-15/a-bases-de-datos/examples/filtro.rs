use almacen::tabla::Filtro;

fn main() {
    let mut f = Filtro::para(10_000);
    for n in 0..10_000 {
        f.meter(format!("socio {n}").as_bytes());
    }
    let olvidadas = (0..10_000)
        .filter(|n| !f.puede_estar(format!("socio {n}").as_bytes()))
        .count();
    let falsas = (0..100_000)
        .filter(|n| f.puede_estar(format!("nadie {n}").as_bytes()))
        .count();
    println!("claves olvidadas: {olvidadas}");
    println!("falsas alarmas: {:.1} %", falsas as f64 / 1000.0);
}
