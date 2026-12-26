use explora::{Azar, Clima, esperados};

#[test]
fn la_lluvia_quita_viajes_y_el_buen_tiempo_los_da() {
    let con = |grados, lluvia| esperados(9.0, 1, 18, Clima { grados, lluvia });
    assert!(con(22.0, 0.0) > con(22.0, 2.0));
    assert!(con(22.0, 0.0) > con(2.0, 0.0));
}

#[test]
fn el_azar_se_repite_y_tiene_la_forma_que_dice() {
    let muchos = |s| -> Vec<f64> {
        let mut a = Azar::nuevo(s);
        (0..20_000).map(|_| a.normal()).collect()
    };
    let x = muchos(5);
    assert_eq!(x, muchos(5));
    let media = x.iter().sum::<f64>() / x.len() as f64;
    let varianza = x.iter().map(|v| (v - media).powi(2)).sum::<f64>() / x.len() as f64;
    assert!(
        media.abs() < 0.03 && (varianza - 1.0).abs() < 0.05,
        "{media} {varianza}"
    );
}
