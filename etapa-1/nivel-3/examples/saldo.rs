fn ingresar(saldo: &mut u64, importe: u64) {
    *saldo += importe;
}

fn retirar(saldo: &mut u64, importe: u64) -> bool {
    match saldo.checked_sub(importe) {
        Some(nuevo) => {
            *saldo = nuevo;
            true
        }
        None => false,
    }
}

fn main() {
    let mut saldo = 1000;
    ingresar(&mut saldo, 250);
    println!("Tras ingresar: {saldo}");
    let aceptado = retirar(&mut saldo, 5000);
    println!("Retirar 5000: {aceptado}, saldo {saldo}");
    let aceptado = retirar(&mut saldo, 1250);
    println!("Retirar 1250: {aceptado}, saldo {saldo}");
}
