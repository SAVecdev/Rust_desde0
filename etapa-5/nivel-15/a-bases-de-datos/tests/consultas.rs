use almacen::consulta::{Catalogo, Fila, Plan, Tabla, Valor};

fn catalogo(con_indices: bool) -> Catalogo {
    let socios: Vec<Fila> = (0..50_i64)
        .map(|n| vec![n.into(), ["Lugo", "Vigo", "León"][n as usize % 3].into()])
        .collect();
    let prestamos: Vec<Fila> = (0..400_i64)
        .map(|n| vec![(n * 7 % 50).into(), (n % 31).into()])
        .collect();
    let mut s = Tabla::nueva(&["id", "ciudad"], socios);
    let mut p = Tabla::nueva(&["socio", "dias"], prestamos);
    if con_indices {
        s = s.con_indice("id").con_indice("ciudad");
        p = p.con_indice("socio");
    }
    let mut c = Catalogo::default();
    c.anadir("socios", s);
    c.anadir("prestamos", p);
    c
}

#[test]
fn el_plan_no_cambia_la_respuesta() -> Result<(), String> {
    for sql in [
        "SELECT * FROM socios WHERE id = 7",
        "SELECT id FROM socios WHERE ciudad = 'Vigo' AND id > 20",
        "SELECT ciudad, dias FROM socios JOIN prestamos ON id = socio WHERE dias > 25 AND ciudad = 'Lugo'",
        "SELECT ciudad, dias FROM prestamos JOIN socios ON id = socio WHERE socio = 14",
    ] {
        let mut a = catalogo(false).consultar(sql)?;
        let mut b = catalogo(true).consultar(sql)?;
        a.sort();
        b.sort();
        assert!(!a.is_empty(), "{sql}");
        assert_eq!(a, b, "{sql}");
    }
    Ok(())
}

#[test]
fn usa_el_indice_cuando_existe() -> Result<(), String> {
    let sql = "SELECT * FROM socios WHERE id = 7";
    assert!(matches!(
        catalogo(true).planear(sql)?,
        Plan::PorIndice { .. }
    ));
    assert!(matches!(
        catalogo(false).planear(sql)?,
        Plan::Filtrar { .. }
    ));
    Ok(())
}

#[test]
fn ordena_y_limita() -> Result<(), String> {
    let filas = catalogo(true).consultar("SELECT id FROM socios ORDER BY id DESC LIMIT 2")?;
    assert_eq!(filas, [vec![Valor::from(49)], vec![Valor::from(48)]]);
    Ok(())
}

#[test]
fn explica_los_errores() {
    for (sql, parte) in [
        ("SELECT", "esperaba un nombre"),
        ("SELECT * FROM nada", "no existe la tabla nada"),
        ("SELECT x FROM socios", "no existe la columna x"),
        ("SELECT * FROM socios WHERE ciudad = 'Lugo", "comilla"),
        ("SELECT * FROM socios LIMIT 1 y más", "sobra"),
    ] {
        let Err(e) = catalogo(true).consultar(sql) else {
            panic!("{sql} debía fallar")
        };
        assert!(e.contains(parte), "{sql}: {e}");
    }
}
