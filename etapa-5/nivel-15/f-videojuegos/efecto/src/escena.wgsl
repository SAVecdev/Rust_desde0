// Dibuja cada edificio, estrella o ventana como un rectángulo de dos triángulos.

struct Pieza {
    @location(0) centro: vec2f,
    @location(1) mitad: vec2f,    // la mitad de su tamaño
    @location(2) color: vec3f,
    @location(3) redonda: f32,    // 1 para recortar un círculo
}

struct AlPixel {
    @builtin(position) posicion: vec4f,
    @location(0) dentro: vec2f,   // de -1 a 1 en cada lado
    @location(1) color: vec3f,
    @location(2) redonda: f32,
}

@vertex
fn vertice(@builtin(vertex_index) i: u32, pieza: Pieza) -> AlPixel {
    // Seis esquinas para dos triángulos.
    var esquinas = array(
        vec2f(-1, -1), vec2f(1, -1), vec2f(1, 1),
        vec2f(-1, -1), vec2f(1, 1), vec2f(-1, 1),
    );
    let esquina = esquinas[i];
    var s: AlPixel;
    s.posicion = vec4f(pieza.centro + esquina * pieza.mitad, 0, 1);
    s.dentro = esquina;
    s.color = pieza.color;
    s.redonda = pieza.redonda;
    return s;
}

@fragment
fn pixel(e: AlPixel) -> @location(0) vec4f {
    if e.redonda > 0.5 && length(e.dentro) > 1.0 {
        discard;
    }
    return vec4f(e.color, 1);
}
