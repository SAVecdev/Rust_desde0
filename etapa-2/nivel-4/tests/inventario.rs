use inventario::{Cantidad, ErrorInventario, ErrorOrden, Inventario, Orden};

fn con_clavos(unidades: u32) -> Inventario {
    let mut inv = Inventario::nuevo();
    inv.alta("clavo", 5).unwrap();
    inv.entrada("clavo", Cantidad::nueva(unidades).unwrap())
        .unwrap();
    inv
}

#[test]
fn una_salida_imposible_no_cambia_nada() {
    let mut inv = con_clavos(10);
    let error = inv.salida("clavo", Cantidad::nueva(11).unwrap());
    assert_eq!(
        error,
        Err(ErrorInventario::SinUnidades {
            nombre: String::from("clavo"),
            quedan: 10
        })
    );
    assert_eq!(inv.buscar("clavo").unwrap().unidades(), 10);
}

#[test]
fn se_puede_vaciar_del_todo() {
    let mut inv = con_clavos(10);
    assert_eq!(inv.salida("clavo", Cantidad::nueva(10).unwrap()), Ok(0));
}

#[test]
fn no_hay_dos_productos_iguales() {
    let mut inv = con_clavos(1);
    assert_eq!(
        inv.alta("clavo", 9),
        Err(ErrorInventario::YaExiste(String::from("clavo")))
    );
    assert_eq!(inv.buscar("clavo").unwrap().precio(), 5);
}

#[test]
fn una_entrada_enorme_no_desborda() {
    let mut inv = con_clavos(1);
    let n = Cantidad::nueva(u32::MAX).unwrap();
    assert_eq!(inv.entrada("clavo", n), Err(ErrorInventario::Demasiadas));
    assert_eq!(inv.buscar("clavo").unwrap().unidades(), 1);
}

#[test]
fn valora_las_existencias() {
    let mut inv = con_clavos(100);
    inv.alta("taladro", 5990).unwrap();
    assert_eq!(inv.valor_total(), 500);
}

#[test]
fn lee_ordenes_correctas() {
    assert_eq!(
        Orden::leer("  ALTA Clavo 5 "),
        Ok(Orden::Alta {
            nombre: String::from("clavo"),
            precio: 5
        })
    );
    assert_eq!(Orden::leer("listar"), Ok(Orden::Listar));
}

#[test]
fn explica_las_incorrectas() {
    assert_eq!(Orden::leer("   "), Err(ErrorOrden::Vacia));
    assert_eq!(
        Orden::leer("salida clavo"),
        Err(ErrorOrden::Uso("salida clavo 30"))
    );
    assert_eq!(
        Orden::leer("entrada clavo 0"),
        Err(ErrorOrden::Cantidad(ErrorInventario::CantidadCero))
    );
    assert_eq!(
        Orden::leer("entrada clavo -3"),
        Err(ErrorOrden::NoEsNumero(String::from("-3")))
    );
    assert!(matches!(
        Orden::leer("bailar"),
        Err(ErrorOrden::Desconocida(_))
    ));
}
