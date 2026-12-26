use cofre::cerrado::{Coste, Fallo, abrir, cerrar};
use cofre::firma;

/// Barato, para que las pruebas no tarden. Es el mínimo que se acepta.
const BARATO: Coste = Coste {
    memoria_kib: 8 * 1024,
    vueltas: 1,
};
const CLAVE: &str = "caballo grapa bateria correcto";
const TROZO: usize = 64 * 1024;
const CABECERA: usize = 49;

fn cerrado(datos: &[u8]) -> Vec<u8> {
    let mut b = Vec::new();
    cerrar(datos, &mut b, CLAVE, BARATO).unwrap();
    b
}

fn abierto(b: &[u8], clave: &str) -> Result<Vec<u8>, Fallo> {
    let mut claro = Vec::new();
    abrir(b, &mut claro, clave).map(|()| claro)
}

#[test]
fn lo_que_entra_sale() {
    for largo in [0, 1, TROZO - 1, TROZO, TROZO + 1, 3 * TROZO] {
        let datos: Vec<u8> = (0..largo).map(|i| (i % 251) as u8).collect();
        assert_eq!(
            abierto(&cerrado(&datos), CLAVE).unwrap(),
            datos,
            "{largo} bytes"
        );
    }
}

#[test]
fn con_otra_contrasena_no_abre() {
    assert!(matches!(
        abierto(&cerrado(b"hola"), "otra cosa larga"),
        Err(Fallo::NoAbre)
    ));
}

#[test]
fn cambiar_cualquier_byte_se_nota() {
    let bueno = cerrado(b"paga 10 euros a Ana");
    for i in 0..bueno.len() {
        let mut malo = bueno.clone();
        malo[i] ^= 1;
        assert!(
            abierto(&malo, CLAVE).is_err(),
            "el byte {i} se puede cambiar"
        );
    }
}

#[test]
fn no_se_puede_cortar_repetir_ni_cambiar_de_orden() {
    let c = cerrado(&vec![7; 3 * TROZO]);
    let t = TROZO + 16;
    let trozo = |i: usize| &c[CABECERA + i * t..CABECERA + (i + 1) * t];
    let armar = |orden: &[usize]| {
        let mut b = c[..CABECERA].to_vec();
        orden.iter().for_each(|&i| b.extend(trozo(i)));
        abierto(&b, CLAVE)
    };
    assert!(armar(&[0, 1, 2]).is_ok());
    for mal in [&[0, 1][..], &[], &[1, 0, 2], &[0, 0, 1, 2], &[0, 2]] {
        assert!(armar(mal).is_err(), "{mal:?}");
    }
}

#[test]
fn dos_veces_lo_mismo_no_se_parece() {
    assert_ne!(cerrado(b"hola")[14..], cerrado(b"hola")[14..]);
}

#[test]
fn un_archivo_ajeno_no_decide_cuanta_memoria_gasto() {
    let mut b = cerrado(b"hola");
    b[6..10].copy_from_slice(&u32::MAX.to_be_bytes());
    assert!(matches!(abierto(&b, CLAVE), Err(Fallo::CosteAbsurdo)));
}

#[test]
fn una_firma_solo_vale_para_su_archivo_y_su_clave() {
    let (ana, luis) = (firma::nueva_clave().unwrap(), firma::nueva_clave().unwrap());
    let f = firma::firmar(&ana, b"version 1");
    assert!(firma::es_suya(
        ana.verifying_key().as_bytes(),
        b"version 1",
        &f
    ));
    assert!(!firma::es_suya(
        ana.verifying_key().as_bytes(),
        b"version 2",
        &f
    ));
    assert!(!firma::es_suya(
        luis.verifying_key().as_bytes(),
        b"version 1",
        &f
    ));
}
