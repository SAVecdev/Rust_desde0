// Toma la escena terminada y le añade agua, ondas y bordes oscuros.

struct Ajustes {
    tiempo: f32,
    orilla: f32,    // a qué altura empieza el agua: 0 arriba, 1 abajo
    fuerza: f32,
}

@group(0) @binding(0) var escena: texture_2d<f32>;
@group(0) @binding(1) var muestreo: sampler;
@group(0) @binding(2) var<uniform> ajustes: Ajustes;

struct AlPixel {
    @builtin(position) posicion: vec4f,
    @location(0) uv: vec2f,
}

// Un solo triángulo enorme que cubre toda la imagen.
@vertex
fn vertice(@builtin(vertex_index) i: u32) -> AlPixel {
    let uv = vec2f(f32((i << 1) & 2), f32(i & 2));
    return AlPixel(vec4f(uv * vec2f(2, -2) + vec2f(-1, 1), 0, 1), uv);
}

@fragment
fn pixel(e: AlPixel) -> @location(0) vec4f {
    var uv = e.uv;
    var tinte = vec3f(1);
    let hondura = uv.y - ajustes.orilla;
    if hondura > 0 {
        // Mirar al otro lado de la orilla: eso es un reflejo.
        uv.y = ajustes.orilla - hondura;
        // Las ondas de cerca son más grandes que las de lejos.
        let onda = sin(hondura * 90 / (0.3 + hondura) + ajustes.tiempo * 3);
        uv.x += onda * hondura * ajustes.fuerza;
        tinte = vec3f(0.45, 0.6, 0.75);
    }
    let color = textureSampleLevel(escena, muestreo, uv, 0).rgb * tinte;
    // Más oscuro cuanto más lejos del centro.
    let borde = 1 - 0.5 * dot(e.uv - 0.5, e.uv - 0.5) * 2;
    return vec4f(color * borde, 1);
}
