fn main() {
    let suma = 0.1_f64 + 0.2;
    let coincide: bool = suma == 0.3;
    println!("Guardado {suma}, visible {suma:.2}, igual {coincide}");
    println!("Cerca: {}", (suma - 0.3).abs() < 0.000001);
    let inicial: char = 'R';
    let ciudad: &str = "Río";
    let copia = String::from(ciudad);
    println!(
        "{inicial}: {} bytes, {} escalares",
        copia.len(),
        copia.chars().count()
    );
}
