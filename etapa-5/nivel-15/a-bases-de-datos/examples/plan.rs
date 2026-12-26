use almacen::consulta::{Catalogo, Tabla};

fn catalogo() -> Catalogo {
    let ciudades = ["Lugo", "Vigo", "León", "Soria", "Teruel"];
    let socios = (0..1000_i64)
        .map(|n| {
            let ciudad = if n < 3 {
                "Lugo"
            } else {
                ciudades[1 + n as usize % 4]
            };
            vec![
                n.into(),
                format!("socio {n}").as_str().into(),
                ciudad.into(),
            ]
        })
        .collect();
    let prestamos = (0..50_000_i64)
        .map(|n| vec![(n * 31 % 1000).into(), (n % 41).into()])
        .collect();
    let mut c = Catalogo::default();
    c.anadir(
        "socios",
        Tabla::nueva(&["id", "nombre", "ciudad"], socios).con_indice("ciudad"),
    );
    c.anadir("prestamos", Tabla::nueva(&["socio", "dias"], prestamos));
    c
}

fn main() -> Result<(), String> {
    let c = catalogo();
    let sql = "SELECT nombre, dias FROM prestamos JOIN socios ON socio = id \
               WHERE ciudad = 'Lugo' AND dias > 37 ORDER BY dias DESC LIMIT 3";
    println!("{}", c.planear(sql)?);
    for fila in c.consultar(sql)? {
        println!("{} lleva {} días", fila[0], fila[1]);
    }
    Ok(())
}
