//! Un almacén es correcto si cumple esto, sea cual sea por dentro.

use adaptadores::{AlmacenDiario, AlmacenMemoria};
use aplicacion::{Almacen, Biblioteca};
use dominio::{Dia, Isbn, SocioId};
use std::path::PathBuf;

const ANA: SocioId = SocioId(1);

fn isbn() -> Isbn {
    "9780306406157".parse().unwrap()
}

fn cumple_el_contrato(mut almacen: impl Almacen) {
    assert_eq!(almacen.socio(ANA).unwrap(), None);
    let mut socio = dominio::Socio::nuevo(ANA);
    almacen.guardar(&socio, None).unwrap();
    assert!(almacen.pendientes(10).unwrap().is_empty());

    let prestado = socio.prestar(isbn(), Dia(10)).unwrap();
    almacen.guardar(&socio, Some(prestado)).unwrap();
    assert_eq!(almacen.socio(ANA).unwrap().as_ref(), Some(&socio));
    assert_eq!(almacen.quien_tiene(isbn()).unwrap(), Some(ANA));

    let devuelto = socio.devolver(isbn(), Dia(12)).unwrap();
    almacen.guardar(&socio, Some(devuelto)).unwrap();
    assert_eq!(almacen.quien_tiene(isbn()).unwrap(), None);

    // Los avisos salen por orden, con números seguidos.
    let pendientes = almacen.pendientes(10).unwrap();
    assert_eq!(pendientes.iter().map(|m| m.id).collect::<Vec<_>>(), [1, 2]);
    assert_eq!(pendientes[0].suceso, prestado);
    assert_eq!(almacen.pendientes(1).unwrap().len(), 1);
    almacen.entregado(1).unwrap();
    almacen.entregado(1).unwrap(); // repetirlo no hace daño
    assert_eq!(almacen.pendientes(10).unwrap()[0].id, 2);
}

struct Archivo(PathBuf);

impl Archivo {
    fn nuevo(nombre: &str) -> Self {
        Self(std::env::temp_dir().join(format!("biblioteca-{}-{nombre}", std::process::id())))
    }
}

impl Drop for Archivo {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

#[test]
fn en_memoria() {
    cumple_el_contrato(AlmacenMemoria::default());
}

#[test]
fn en_disco() {
    let archivo = Archivo::nuevo("contrato");
    cumple_el_contrato(AlmacenDiario::abrir(&archivo.0).unwrap());
}

/// Corta el archivo en cada byte. El préstamo y su aviso están los dos o no
/// está ninguno.
#[test]
fn un_corte_no_separa_el_cambio_de_su_aviso() {
    let archivo = Archivo::nuevo("corte");
    let mut b = Biblioteca::nueva(AlmacenDiario::abrir(&archivo.0).unwrap());
    b.alta(ANA).unwrap();
    b.prestar(ANA, isbn(), Dia(10)).unwrap();
    drop(b);
    let entero = std::fs::read(&archivo.0).unwrap();
    let mut con_prestamo = 0;
    for corte in 0..=entero.len() {
        std::fs::write(&archivo.0, &entero[..corte]).unwrap();
        let almacen = AlmacenDiario::abrir(&archivo.0).unwrap();
        let prestamos = almacen
            .socio(ANA)
            .unwrap()
            .map_or(0, |s| s.prestamos().len());
        assert_eq!(
            prestamos,
            almacen.pendientes(10).unwrap().len(),
            "corte en {corte}"
        );
        con_prestamo += prestamos;
    }
    assert_eq!(con_prestamo, 1);
}
