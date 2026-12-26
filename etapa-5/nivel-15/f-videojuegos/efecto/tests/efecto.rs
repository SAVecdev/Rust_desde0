use efecto::{Ajustes, Pieza, Pintor};

const SIN_ONDAS: Ajustes = Ajustes {
    tiempo: 0.0,
    orilla: 0.5,
    fuerza: 0.0,
    hueco: 0.0,
};

#[test]
fn el_agua_refleja_lo_de_arriba() {
    let pintor = pollster::block_on(Pintor::nuevo()).expect("hace falta una tarjeta o un emulador");
    // Un cuadrado verde arriba a la izquierda, y nada más.
    let pieza = Pieza {
        centro: [-0.5, 0.5],
        mitad: [0.2, 0.2],
        color: [0.0, 1.0, 0.0],
        redonda: 0.0,
    };
    // Un ancho que no es múltiplo de 64, para probar el relleno de las filas.
    let imagen = pintor
        .pintar(100, 100, &[pieza], SIN_ONDAS)
        .expect("se pinta");
    let verde = |x, y| imagen.get_pixel(x, y).0[1];
    assert!(verde(25, 25) > 200, "la pieza");
    assert!(verde(25, 75) > 100, "su reflejo");
    assert!(verde(25, 75) < verde(25, 25), "más apagado");
    assert!(
        verde(75, 25) < 30 && verde(75, 75) < 30,
        "nada a la derecha"
    );
}
