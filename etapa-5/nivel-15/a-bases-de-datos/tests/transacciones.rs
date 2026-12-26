use almacen::base::{Base, ErrorBase};
use almacen::disco::{DiscoDePrueba, DiscoReal};
use std::thread;

fn texto(v: Option<Vec<u8>>) -> Option<String> {
    v.map(|v| String::from_utf8_lossy(&v).into_owned())
}

#[test]
fn cada_transaccion_ve_su_foto() -> Result<(), ErrorBase> {
    let base = Base::abrir(DiscoDePrueba::nuevo(), 100)?;
    let mut tx = base.empezar();
    tx.poner("a", "1");
    tx.confirmar()?;

    let vieja = base.empezar();
    for n in 2..30 {
        let mut tx = base.empezar();
        tx.poner("a", n.to_string());
        tx.confirmar()?;
    }
    base.compactar()?;
    assert_eq!(texto(vieja.leer("a")?).as_deref(), Some("1"));
    assert_eq!(texto(base.empezar().leer("a")?).as_deref(), Some("29"));
    drop(vieja);
    base.compactar()?;
    Ok(())
}

#[test]
fn gana_la_primera_en_confirmar() -> Result<(), ErrorBase> {
    let base = Base::abrir(DiscoDePrueba::nuevo(), 1000)?;
    let (mut x, mut y, mut z) = (base.empezar(), base.empezar(), base.empezar());
    x.poner("a", "de x");
    y.poner("a", "de y");
    z.poner("b", "de z");
    x.confirmar()?;
    assert!(matches!(y.confirmar(), Err(ErrorBase::Conflicto(c)) if c == b"a"));
    z.confirmar()?;
    Ok(())
}

#[test]
fn ocho_hilos_no_pierden_ni_una() -> Result<(), ErrorBase> {
    let base = Base::abrir(DiscoDePrueba::nuevo(), 500)?;
    thread::scope(|s| {
        for _ in 0..8 {
            s.spawn(|| {
                let mut hechas = 0;
                while hechas < 50 {
                    let mut tx = base.empezar();
                    let Ok(valor) = tx.leer("n") else {
                        panic!("lectura")
                    };
                    let n: u32 = texto(valor).and_then(|t| t.parse().ok()).unwrap_or(0);
                    tx.poner("n", (n + 1).to_string());
                    match tx.confirmar() {
                        Ok(_) => hechas += 1,
                        Err(ErrorBase::Conflicto(_)) => {}
                        Err(e) => panic!("{e}"),
                    }
                }
            });
        }
    });
    assert_eq!(texto(base.empezar().leer("n")?).as_deref(), Some("400"));
    Ok(())
}

#[test]
fn en_un_disco_de_verdad() -> Result<(), ErrorBase> {
    let carpeta = std::env::temp_dir().join(format!("almacen-{}", std::process::id()));
    for vuelta in 0..3 {
        let base = Base::abrir(DiscoReal::abrir(&carpeta)?, 200)?;
        assert_eq!(base.empezar().con_prefijo("")?.len(), vuelta * 20);
        for n in 0..20 {
            let mut tx = base.empezar();
            tx.poner(format!("{vuelta}-{n}"), "x");
            tx.confirmar()?;
        }
        base.compactar()?;
        assert!(base.resumen().tablas <= 1);
    }
    std::fs::remove_dir_all(carpeta)?;
    Ok(())
}
