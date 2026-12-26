use motor::bucle::PasoFijo;
use motor::entrada::Entrada;
use motor::mundo::Mundo;
use motor::plataformas::{Mando, Mapa, Personaje, TAMANO};
use motor::vector::{Transformacion, V2, v2};

#[test]
fn el_paso_fijo_no_pierde_ni_regala_tiempo() {
    let mut reloj = PasoFijo::new(60);
    let total: u32 = (0..1000).map(|_| reloj.pasos(0.0137)).sum();
    assert_eq!(total, (13.7 * 60.0) as u32);
    assert!((0.0..1.0).contains(&reloj.resto()));
    assert_eq!(reloj.pasos(3600.0), 15, "una hora dormido no se recupera");
}

#[test]
fn mantener_no_es_pulsar_muchas_veces() {
    let mut e = Entrada::default();
    e.pulsar('s');
    assert!(e.esta('s') && e.acaba('s'));
    e.fin_del_paso();
    e.pulsar('s'); // el sistema la repite
    assert!(e.esta('s') && !e.acaba('s'));
    e.soltar('s');
    e.pulsar('s');
    assert!(e.acaba('s'));
}

#[test]
fn una_pulsacion_muy_rapida_no_se_pierde() {
    let mut e = Entrada::default();
    e.pulsar('s');
    e.soltar('s'); // antes de que llegue el paso
    assert!(!e.esta('s') && e.acaba('s'));
}

#[test]
fn una_entidad_vieja_no_senala_a_la_nueva() {
    let mut m = Mundo::default();
    let vieja = m.nacer();
    m.poner(vieja, 7u32);
    m.morir(vieja);
    let nueva = m.nacer(); // aprovecha la misma casilla
    assert!(m.vive(nueva) && !m.vive(vieja));
    assert_eq!(m.leer::<u32>(nueva), None, "no hereda componentes");
    m.poner(vieja, 9u32); // no hace nada
    assert_eq!(m.leer::<u32>(nueva), None);
}

#[test]
fn transformar_un_hijo_es_transformar_dos_veces() {
    let padre = Transformacion {
        posicion: v2(10.0, 5.0),
        giro: 1.2,
        escala: 2.0,
    };
    let hijo = Transformacion {
        posicion: v2(1.0, 0.0),
        giro: -0.3,
        escala: 0.5,
    };
    let punto = v2(3.0, -4.0);
    let (a, b) = (
        padre.con_hijo(&hijo).aplicar(punto),
        padre.aplicar(hijo.aplicar(punto)),
    );
    assert!((a - b).largo() < 1e-4);
    assert_eq!(V2::CERO.unitario(), V2::CERO, "sin dividir entre cero");
}

const CUEVA: &str = "\
####################
#..................#
#...##......#......#
#.........#.#...#..#
#..#......#.....#..#
#......#......####.#
#.#....#...........#
####################";

/// Juega al azar durante horas y comprueba que nunca acaba dentro de una pared.
#[test]
fn nadie_atraviesa_paredes() {
    let mapa = Mapa::leer(CUEVA);
    let mut azar = 12345u32;
    let mut p = Personaje::en(v2(1.2, 1.2));
    let (mut mando, mut suelos) = (Mando::default(), 0);
    for paso in 0..500_000 {
        azar = azar.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        if azar >> 28 == 0 {
            mando.rumbo = [-1.0, 0.0, 1.0][(azar >> 8) as usize % 3];
            mando.mantiene = azar & 0x1000 != 0;
        }
        mando.salta = azar >> 27 == 1;
        p.paso(&mapa, mando);
        assert!(!mapa.choca(p.posicion, TAMANO), "paso {paso}: {p:?}");
        suelos += u32::from(p.en_suelo);
    }
    assert!(suelos > 1000);
}

/// Cuántos pasos después de dejar el suelo se admite un salto.
#[test]
fn saltar_un_pelo_tarde_vale() {
    let mapa = Mapa::leer(&format!(
        "{0}{0}{0}##....\n{0}{0}{0}{0}{0}{0}{0}{0}",
        "......\n"
    ));
    let salta_tras = |retraso: u32| {
        let mut p = Personaje::en(v2(0.5, 2.0));
        let mut fuera = 0;
        for _ in 0..40 {
            let mando = Mando {
                rumbo: 1.0,
                salta: fuera == retraso,
                mantiene: true,
            };
            p.paso(&mapa, mando);
            if p.posicion.x > 2.0 {
                fuera += 1;
            }
            if p.velocidad.y < -10.0 {
                return true;
            }
        }
        false
    };
    assert!(salta_tras(1) && salta_tras(3));
    assert!(!salta_tras(12));
}
