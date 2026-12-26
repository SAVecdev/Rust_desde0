use aprende::cinta::Cinta;
use aprende::lineal::{Lineal, Receta};

/// La derivada de verdad se puede medir: mover un poco y mirar.
#[test]
fn la_cinta_coincide_con_mover_un_poco() {
    let cuenta = |v: [f64; 3]| {
        let mut c = Cinta::default();
        let n = v.map(|x| c.dato(x));
        let ab = c.por(n[0], n[1]);
        let t = c.tanh(ab);
        let r = c.resta(t, n[2]);
        let cuadrado = c.por(r, r);
        let fin = c.suma(cuadrado, n[0]); // n[0] se usa dos veces, a propósito
        let g = c.gradientes(fin);
        (c.valor(fin), n.map(|n| g[n]))
    };
    let punto = [0.7, -1.3, 0.4];
    let (_, gradiente) = cuenta(punto);
    for i in 0..3 {
        let mover = |cuanto: f64| {
            let mut p = punto;
            p[i] += cuanto;
            cuenta(p).0
        };
        let medida = (mover(1e-5) - mover(-1e-5)) / 2e-5;
        assert!(
            (gradiente[i] - medida).abs() < 1e-8,
            "{i}: {} y {medida}",
            gradiente[i]
        );
    }
}

#[test]
fn recupera_una_formula_conocida() {
    let filas: Vec<Vec<f64>> = (0..50)
        .map(|i| vec![f64::from(i), f64::from(i * i % 17) * 1000.0])
        .collect();
    let real: Vec<f64> = filas
        .iter()
        .map(|f| 3.0 * f[0] - 0.002 * f[1] + 5.0)
        .collect();
    let m = Lineal::entrenar(
        &filas,
        &real,
        Receta {
            vueltas: 2000,
            ritmo: 0.1,
            freno: 0.0,
        },
    );
    assert!((m.predecir(&[100.0, 4000.0]) - 297.0).abs() < 1e-6);
}

#[test]
fn una_columna_que_no_cambia_no_estropea_nada() {
    let filas = vec![vec![1.0, 7.0], vec![2.0, 7.0], vec![3.0, 7.0]];
    let m = Lineal::entrenar(
        &filas,
        &[2.0, 4.0, 6.0],
        Receta {
            vueltas: 2000,
            ritmo: 0.1,
            freno: 0.0,
        },
    );
    assert!((m.predecir(&[4.0, 7.0]) - 8.0).abs() < 1e-6);
}

#[test]
fn a_vueltas_y_de_golpe_llegan_al_mismo_sitio() {
    let filas: Vec<Vec<f64>> = (0..40)
        .map(|i| vec![f64::from(i), f64::from(i * 7 % 13)])
        .collect();
    let real: Vec<f64> = (0..40).map(|i| f64::from(i * i % 23)).collect();
    for freno in [0.0, 0.3] {
        let a = Lineal::entrenar(
            &filas,
            &real,
            Receta {
                vueltas: 5000,
                ritmo: 0.1,
                freno,
            },
        );
        let b = Lineal::directo(&filas, &real, freno);
        assert!((a.predecir(&[9.0, 2.0]) - b.predecir(&[9.0, 2.0])).abs() < 1e-6);
    }
}
