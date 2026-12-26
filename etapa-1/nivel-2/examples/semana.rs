fn main() {
    let puesto: (&str, u32, bool) = ("Norte", 12, true);
    let (nombre, numero, abierto) = puesto;
    let mut ventas: [u32; 4] = [4, 7, 0, 9];
    println!("{nombre} {numero} abierto {abierto}");
    println!("Segundo {}", ventas[1]);
    ventas[2] = 2;
    let centro = &ventas[1..3];
    println!("Centro {centro:?}");
    println!("Último {:?}, fuera {:?}", ventas.get(3), ventas.get(4));
}
