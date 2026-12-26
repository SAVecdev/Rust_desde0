fn vender(libres: u32, pedido: u32) -> (u32, &'static str) {
    if pedido == 0 {
        (libres, "Cantidad inválida")
    } else if pedido > libres {
        (libres, "Sin plazas suficientes")
    } else {
        (libres - pedido, "Venta aceptada")
    }
}

fn main() {
    for pedido in [0, 3, 4] {
        let (saldo, aviso) = vender(3, pedido);
        let estado = if saldo == 0 { "lleno" } else { "abierto" };
        println!("{pedido}: {aviso}, quedan {saldo}, {estado}");
    }
}
