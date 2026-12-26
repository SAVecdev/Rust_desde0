fn repartir(piezas: u32, capacidad: u32) -> Option<(u32, u32)> {
    if capacidad == 0 {
        return None;
    }
    Some((piezas / capacidad, piezas % capacidad))
}

fn main() {
    println!("{:?}", repartir(23, 4));
    println!("{:?}", repartir(0, 4));
    println!("{:?}", repartir(23, 0));
}
