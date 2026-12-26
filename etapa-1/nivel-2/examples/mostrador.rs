const TOTAL: u32 = 2;

fn atender(disponibles: u32, orden: &str) -> (u32, &'static str) {
    match orden {
        "P" if disponibles > 0 => (disponibles - 1, "Prestado"),
        "P" => (disponibles, "Agotado"),
        "D" if disponibles < TOTAL => (disponibles + 1, "Devuelto"),
        "D" => (disponibles, "Sin préstamo"),
        "C" => (disponibles, "Consulta"),
        _ => (disponibles, "Orden inválida"),
    }
}

fn main() {
    let jornada = ["D", "P", "P", "P", "C", "D", "X", "P", "D", "D"];
    let mut disponibles = TOTAL;
    let mut concedidos = 0;
    for orden in jornada {
        let (nuevo, mensaje) = atender(disponibles, orden);
        if mensaje == "Prestado" {
            concedidos += 1;
        }
        disponibles = nuevo;
        println!("{mensaje}, {disponibles}");
    }
    println!("Préstamos concedidos: {concedidos}");
}

#[test]
fn respeta_los_limites() {
    assert_eq!(atender(2, "D"), (2, "Sin préstamo"));
    assert_eq!(atender(1, "P"), (0, "Prestado"));
    assert_eq!(atender(0, "P"), (0, "Agotado"));
    assert_eq!(atender(1, "p"), (1, "Orden inválida"));
}
