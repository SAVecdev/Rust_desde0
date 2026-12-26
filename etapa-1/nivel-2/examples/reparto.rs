fn main() {
    let piezas = 17;
    for capacidad in [5, 0] {
        let exacto = capacidad != 0 && piezas % capacidad == 0;
        println!("Capacidad {capacidad}, exacto {exacto}");
        if capacidad > 0 {
            println!(
                "Grupos {}, sobran {}",
                piezas / capacidad,
                piezas % capacidad
            );
        }
    }
    println!("Negativos: {} y {}", -17 / 5, -17 % 5);
    let permisos = 0b0101_u8;
    println!("Puede leer: {}", permisos & 0b0001 != 0);
}
