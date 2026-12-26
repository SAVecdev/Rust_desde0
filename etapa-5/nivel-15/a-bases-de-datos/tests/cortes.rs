//! Corta la luz en cada operación posible y comprueba qué queda.

use almacen::base::{Base, ErrorBase};
use almacen::disco::DiscoDePrueba;
use std::collections::BTreeMap;

type Foto = BTreeMap<Vec<u8>, Vec<u8>>;

/// Ejecuta transacciones inventadas. Devuelve el estado tras cada una confirmada
/// y, si la última falló, también el estado al que habría llegado.
fn trabajar(disco: &DiscoDePrueba, semilla: u64) -> (Vec<Foto>, Option<Foto>) {
    let mut fotos = vec![Foto::new()];
    let Ok(base) = Base::abrir(disco.clone(), 400) else {
        return (fotos, None);
    };
    let mut n = semilla;
    let mut azar = |tope: u64| {
        n = n
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (n >> 33) % tope
    };
    for paso in 0..40 {
        let mut nueva = fotos[fotos.len() - 1].clone();
        let mut tx = base.empezar();
        for _ in 0..=azar(3) {
            let clave = format!("clave {}", azar(9)).into_bytes();
            if azar(4) == 0 {
                tx.borrar(clave.clone());
                nueva.remove(&clave);
            } else {
                let valor = format!("valor {paso}").into_bytes();
                tx.poner(clave.clone(), valor.clone());
                nueva.insert(clave, valor);
            }
        }
        match tx.confirmar() {
            Ok(_) => fotos.push(nueva),
            Err(_) => return (fotos, Some(nueva)),
        }
        if paso % 13 == 12 && base.compactar().is_err() {
            return (fotos, None);
        }
    }
    (fotos, None)
}

fn contenido(disco: &DiscoDePrueba) -> Result<Foto, ErrorBase> {
    let base = Base::abrir(disco.clone(), 400)?;
    Ok(base.empezar().con_prefijo("")?.into_iter().collect())
}

#[test]
fn ningun_corte_pierde_lo_confirmado() -> Result<(), ErrorBase> {
    let entero = DiscoDePrueba::nuevo();
    let (fotos, _) = trabajar(&entero, 1);
    assert_eq!(Some(&contenido(&entero)?), fotos.last());
    let total = entero.operaciones();
    assert!(total > 100);
    for corte in 1..=total {
        for parte in 0..=4 {
            let disco = DiscoDePrueba::nuevo();
            disco.cortar_en(corte);
            let (fotos, dudosa) = trabajar(&disco, 1);
            disco.encender(parte);
            let queda = contenido(&disco)?;
            let bien = Some(&queda) == fotos.last() || Some(&queda) == dudosa.as_ref();
            assert!(bien, "corte {corte}, parte {parte}: {queda:?}");
        }
    }
    Ok(())
}

#[test]
fn se_puede_cortar_durante_la_recuperacion() -> Result<(), ErrorBase> {
    for corte in 1..60 {
        let disco = DiscoDePrueba::nuevo();
        disco.cortar_en(corte);
        let (fotos, dudosa) = trabajar(&disco, 2);
        disco.encender(2);
        disco.cortar_en(1);
        let _ = contenido(&disco);
        disco.encender(2);
        let queda = contenido(&disco)?;
        assert!(
            Some(&queda) == fotos.last() || Some(&queda) == dudosa.as_ref(),
            "corte {corte}"
        );
    }
    Ok(())
}
