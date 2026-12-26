use editor::filtros::Filtro;
use editor::imagen::Imagen;

const TODOS: [Filtro; 5] = [
    Filtro::Gris,
    Filtro::Invertir,
    Filtro::Aclarar,
    Filtro::Desenfocar,
    Filtro::Bordes,
];

/// Una imagen inventada, siempre la misma.
fn manchas(ancho: u32, alto: u32) -> Imagen {
    let mut n = 1_u32;
    let bytes = (0..ancho * alto * 4)
        .map(|_| {
            n = n.wrapping_mul(1_103_515_245).wrapping_add(12_345);
            (n >> 16) as u8
        })
        .collect();
    Imagen::nueva(ancho, alto, bytes).expect("el tamaño es correcto")
}

#[test]
fn con_fuerza_cero_no_cambia_nada() {
    for tamano in [(1, 1), (7, 3), (3, 7)] {
        let imagen = manchas(tamano.0, tamano.1);
        for f in TODOS {
            assert_eq!(f.aplicar(&imagen, 0), imagen, "{f:?} {tamano:?}");
        }
    }
}

#[test]
fn invertir_dos_veces_devuelve_el_original() {
    let imagen = manchas(9, 5);
    let vuelta = Filtro::Invertir.aplicar(&Filtro::Invertir.aplicar(&imagen, 100), 100);
    assert_eq!(vuelta, imagen);
}

#[test]
fn una_imagen_lisa_no_tiene_bordes_y_no_se_desenfoca() {
    let lisa = Imagen::nueva(6, 6, [90, 120, 40, 255].repeat(36)).expect("el tamaño es correcto");
    assert_eq!(Filtro::Desenfocar.aplicar(&lisa, 100), lisa);
    assert!(
        Filtro::Bordes
            .aplicar(&lisa, 100)
            .bytes()
            .as_chunks::<4>()
            .0
            .iter()
            .all(|p| *p == [0, 0, 0, 255])
    );
}

/// El desenfoque rápido da lo mismo que la versión tonta en dos pasadas.
#[test]
fn desenfoque_igual_que_la_version_tonta() {
    let imagen = manchas(11, 8);
    for radio in [1_isize, 2, 6] {
        let tonta = |i: &Imagen, dx: isize, dy: isize| {
            i.generar(|x, y| {
                let mut suma = [0_u32; 4];
                for k in -radio..=radio {
                    let p = i.pixel(x + k * dx, y + k * dy);
                    (0..4).for_each(|c| suma[c] += u32::from(p[c]));
                }
                let n = 2 * radio as u32 + 1;
                suma.map(|s| ((s + n / 2) / n) as u8)
            })
        };
        let esperada = tonta(&tonta(&imagen, 1, 0), 0, 1);
        assert_eq!(
            Filtro::Desenfocar.aplicar(&imagen, radio as u8 * 5),
            esperada,
            "radio {radio}"
        );
    }
}

#[test]
fn rechaza_tamanos_que_no_cuadran() {
    assert!(Imagen::nueva(2, 2, vec![0; 15]).is_err());
    assert!(Imagen::nueva(0, 0, vec![]).is_err());
    assert!(Imagen::nueva(u32::MAX, u32::MAX, vec![0; 4]).is_err());
}
