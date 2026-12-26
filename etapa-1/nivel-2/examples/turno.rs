const AFORO: u32 = 12;

fn main() {
    let apertura = AFORO;
    let mut libres = apertura;
    libres -= 3;
    println!("Después de vender: {libres}");
    libres += 1;
    let ocupadas = AFORO - libres;
    println!("Inicio {apertura}, libres {libres}, ocupadas {ocupadas}");
}
