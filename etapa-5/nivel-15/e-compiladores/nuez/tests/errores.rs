//! Cada programa malo produce el error que toca, donde toca.
use nuez::analizar;

/// Los mensajes, con el trozo de texto que señala cada uno.
fn errores(texto: &str) -> Vec<(String, &str)> {
    let errores = analizar(texto).err().unwrap_or_default();
    (errores.into_iter())
        .map(|e| (e.mensaje, &texto[e.zona]))
        .collect()
}

#[test]
fn senalan_el_sitio() {
    for (cuerpo, mensaje, donde) in [
        ("escribe año;", "no existe «año»", "año"),
        (
            "escribe 1 + cierto;",
            "esperaba Entero y es Logico",
            "cierto",
        ),
        ("si 3 { }", "esperaba Logico y es Entero", "3"),
        ("escribe f(1, 2);", "«f» recibe 1 y le das 2", "f(1, 2)"),
        (
            "sea x = f(1) == 2 == 3;",
            "esperaba Logico y es Entero",
            "3",
        ),
        ("sea x: Logico = 3;", "esperaba Logico y es Entero", "3"),
        (
            "escribe 99999999999999999999;",
            "este número no cabe en 64 bits",
            "99999999999999999999",
        ),
        ("escribe 1 @ 2;", "no sé qué es «@»", "@"),
        ("si cierto { sea y = 1; } escribe y;", "no existe «y»", "y"),
        (
            "sea x = principal();",
            "esto no produce ningún valor",
            "principal()",
        ),
    ] {
        let texto = format!("fun f(n) {{ n * 2 }}\nfun principal() -> Nada {{ {cuerpo} }}");
        let hallados = errores(&texto);
        assert_eq!(
            hallados.first(),
            Some(&(mensaje.to_string(), donde)),
            "{cuerpo}: {hallados:?}"
        );
    }
}

#[test]
fn encuentra_varios_de_una_vez() {
    let texto = "fun principal() { sea a = ; sea b = 3 3; escribe c; }\nfun ( ) {}\nfun g() { ) }";
    assert_eq!(errores(texto).len(), 4);
}

#[test]
fn deduce_entre_funciones() {
    assert!(errores("fun principal() { escribe g(1); } fun g(x) { si x > 0 { h(x) } sino { 0 } } fun h(y) { y }").is_empty());
    let e = errores("fun eco(x) { x } fun principal() { }");
    assert_eq!(
        e[1],
        ("no puedo deducir el tipo de «x»: escríbelo".into(), "x")
    );
}

#[test]
fn ningun_texto_lo_tumba() {
    let base = include_str!("../programas/primos.nz");
    // Cortado por cualquier sitio y con cualquier letra cambiada: error o no, pero sin pánico.
    for (i, _) in base.char_indices() {
        let _ = analizar(&base[..i]);
        for mala in ["(", "}", "si", "\"", "ñ", "-"] {
            let mut texto = base[..i].to_string();
            texto.push_str(mala);
            texto.extend(base[i..].chars().skip(1));
            for e in analizar(&texto).err().unwrap_or_default() {
                let _ = e.dibujar(&texto);
            }
        }
    }
    let hondo = "(".repeat(100_000);
    assert!(!errores(&format!("fun principal() {{ escribe {hondo}")).is_empty());
}
