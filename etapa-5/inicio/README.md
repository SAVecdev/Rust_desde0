# Repaso de entrada a la etapa 5

[Libro](../../README.md) · [Etapa 5](../README.md) · [Mapa](../../MAPA.md)

> **Pregunta de partida.** ¿Tengo lo necesario para especializarme, y por dónde empiezo?
>
> **Al terminar podrás** saber qué te falta repasar, leer un programa de Rust que junta todas las piezas del lenguaje y elegir itinerario por razones tuyas.

Este tomo se puede leer sin los anteriores si ya escribes Rust. No hace falta ser experto: hace falta que el lenguaje no te estorbe mientras piensas en otra cosa. Eso es lo que mide la prueba.

## La prueba

En papel y sin ejecutar. Las respuestas están al final.

**1.** ¿Qué imprime?

```rust
let mut v = vec![3, 1, 2];
let mayor = *v.iter().max().unwrap();
v.push(mayor);
v.sort();
println!("{v:?} {}", v.iter().filter(|n| **n == mayor).count());
```

**2.** Quitas el asterisco de `*v.iter().max()` y deja de compilar en `v.push`. ¿Por qué?

**3.** ¿Qué dice la firma `fn leer(b: &[u8]) -> Result<&str, Fallo>` sobre el texto que devuelve?

**4.** ¿Cuándo escoges `Box<dyn Trait>` y cuándo `impl Trait`?

**5.** Dos hilos suman en un `Arc<Mutex<u64>>`. ¿Qué evita `Mutex`, y qué evita `Arc`?

**6.** ¿Qué promete quien escribe `unsafe { … }`, y a quién?

**7.** ¿Cuándo se ejecuta el código de una función `async`?

**8.** Tienes una función y sospechas que es lenta. ¿Qué haces **antes** de cambiarla?

Con seis o más, adelante. Con cuatro o cinco, lee el programa de abajo con calma. Con menos, te vendrá bien volver a las etapas 2 y 3: no por orgullo, sino porque aquí las explicaciones van a otra cosa.

## Un programa con todas las piezas

Guarda notas en bytes: cada una es un largo y un texto. Es muy pequeño y tiene casi todo lo que vas a encontrar en los ocho itinerarios.

```rust
use std::fmt;

// 1. Un enum con datos: los fallos posibles, uno por uno.
#[derive(Debug, PartialEq)]
enum Fallo {
    Cortado { faltan: usize },
    NoEsTexto,
}

// 2. Un trait de la biblioteca, implementado para un tipo nuestro.
impl fmt::Display for Fallo {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Fallo::Cortado { faltan } => write!(f, "faltan {faltan} bytes"),
            Fallo::NoEsTexto => f.write_str("no es texto"),
        }
    }
}
impl std::error::Error for Fallo {}

// 3. Un struct que no posee nada: solo mira. Por eso lleva una vida, 'a.
struct Notas<'a> {
    resto: &'a [u8],
}

// 4. Un iterador propio. Con `next` basta, y los demás métodos vienen solos.
impl<'a> Iterator for Notas<'a> {
    type Item = Result<&'a str, Fallo>;

    fn next(&mut self) -> Option<Self::Item> {
        let (&largo, resto) = self.resto.split_first()?;
        let largo = usize::from(largo);
        let Some((nota, resto)) = resto.split_at_checked(largo) else {
            let faltan = largo - resto.len();
            self.resto = &[]; // no se puede seguir
            return Some(Err(Fallo::Cortado { faltan }));
        };
        self.resto = resto;
        Some(std::str::from_utf8(nota).map_err(|_| Fallo::NoEsTexto))
    }
}

// 5. Genérica: acepta un archivo, un Vec o una conexión.
fn escribir(salida: &mut impl std::io::Write, nota: &str) -> std::io::Result<()> {
    let largo = u8::try_from(nota.len()).map_err(std::io::Error::other)?;
    salida.write_all(&[largo])?;
    salida.write_all(nota.as_bytes())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut bytes = Vec::new();
    for nota in ["pan", "leche", "piñones"] {
        escribir(&mut bytes, nota)?;
    }
    println!("{} bytes: {:?}", bytes.len(), &bytes[..4]);

    // 6. `collect` junta los aciertos, o se queda con el primer fallo.
    let todas: Result<Vec<_>, _> = Notas { resto: &bytes }.collect();
    println!("{:?}", todas?);

    bytes.truncate(12);
    for nota in (Notas { resto: &bytes }) {
        match nota {
            Ok(n) => println!("leída: {n}"),
            Err(e) => println!("fallo: {e}"),
        }
    }
    Ok(())
}
```

```text
19 bytes: [3, 112, 97, 110]
["pan", "leche", "piñones"]
leída: pan
leída: leche
fallo: faltan 7 bytes
```

Fíjate en cinco costumbres que se repiten en todo el tomo:

* **Los bytes de fuera no son de fiar.** El largo lo dice el dato, y se comprueba con `split_at_checked` antes de cortar. Nunca `[..largo]` a pelo.
* **Los fallos son valores**, con lo justo para entender qué pasó.
* **Mirar en lugar de copiar.** `Notas` no reserva memoria: devuelve trozos del original.
* **Los tamaños se convierten con `try_from`**, no con `as`, que recorta en silencio.
* **La función no sabe a dónde escribe.** Por eso se prueba con un `Vec` y se usa con un archivo.

### Juega un poco

Tres cambios de cinco minutos. Predice antes de ejecutar:

1. Cambia `bytes.truncate(12)` por `truncate(5)`. ¿Cuántas notas se leen y qué fallo sale?
2. Escribe una nota de 300 letras. ¿Quién se queja, y cuándo?
3. Añade `bytes[1] = 0xff` antes de leer. ¿Se pierden también las demás?

<details>
<summary>Ver las respuestas</summary>

1. `pan` ocupa 4 bytes. Queda uno, el largo de `leche`, que dice 5. Se lee una nota y sale `faltan 5 bytes`.
2. `escribir`, antes de escribir nada, porque 300 no cabe en un `u8`. Con `as u8` se habría guardado 44, y el resto del archivo se leería mal sin ningún aviso.
3. No. `pan` da `NoEsTexto` y el iterador sigue, porque ya había avanzado. En cambio, `collect` se quedaría solo con el fallo.

</details>

## Palabras que se dan por sabidas

| Término | Recordatorio de una línea |
|---|---|
| Propiedad y préstamo | Cada valor tiene un dueño; los demás lo miran con `&` o lo cambian de uno en uno con `&mut` |
| Vida (`'a`) | Una etiqueta que une una referencia con aquello que mira |
| Trait | Una lista de capacidades que un tipo cumple |
| Genérico | Código escrito una vez para muchos tipos, resuelto al compilar |
| `dyn` | Lo mismo, decidido al ejecutar |
| `Send` y `Sync` | Un valor puede cambiar de hilo, o mirarse desde varios |
| Futuro | Un trabajo que avanza cuando alguien lo empuja |
| Invariante | Algo que debe ser verdad siempre, entre una operación y la siguiente |
| Montículo y pila | Memoria pedida a mano, y memoria de las funciones en marcha |
| Paquete (*crate*) | La unidad que compila Cargo, con su `Cargo.toml` |

## Elegir itinerario

No elijas por lo que «tiene salida». Vas a pasar meses con esto, muchas veces de noche, y solo se sostiene lo que te gusta. Tres preguntas ayudan más:

**¿Qué te enfada cuando no funciona?** Perder datos: A. Que algo sea inseguro: G. Que vaya a tirones: F. No entender por qué: D o E.

**¿Dónde quieres ver el resultado?** En la mesa: B. En un navegador: C. En la pantalla, moviéndose: F. En un número que mejora: H.

**¿Cuánto rato quieres estar a oscuras?** En F y C ves algo el primer día. En D y E pasas ratos largos con números y letras, y la recompensa llega de golpe.

| | Necesita, además de Rust | Funciona en Windows | Relacionado con |
|---|---|---|---|
| A · Bases de datos | Nada | Sí | D, H |
| B · Embebidos | Un emulador, o una placa Pico de unos pocos euros | Sí | D |
| C · WebAssembly | Un navegador | Sí | F, G |
| D · Núcleos | Un emulador; el módulo de Linux, WSL2 o una máquina virtual | Casi todo | A, B, G |
| E · Compiladores | Nada | Sí | D |
| F · Videojuegos | Paciencia con la primera compilación | Sí | C |
| G · Seguridad | WSL2 para una parte del capítulo 2 | Casi todo | Todos |
| H · Datos e IA | Python para un capítulo | Sí | A |

¿Dudas entre dos? Haz el **primer** capítulo de los dos. Son dos tardes, y al final lo sabrás. Y si dudas entre los ocho, empieza por el que tenga la pregunta que más te haya picado al leerla.

## Respuestas de la prueba

1. `[1, 2, 3, 3] 2`.
2. Sin el asterisco, `mayor` es una referencia a un elemento de `v`. Al añadir otro, el `Vec` podría mudarse de sitio y dejarla apuntando a la nada. Rust no lo permite mientras la referencia se vaya a usar después.
3. Que es un trozo de `b`: no se ha copiado, y no puede vivir más que `b`.
4. `impl` cuando el tipo es uno solo, aunque no lo digas. `Box<dyn>` cuando hay que mezclar varios o decidir al ejecutar.
5. `Mutex` evita que los dos cambien el número a la vez. `Arc` evita que se libere mientras alguno lo usa.
6. Que se cumplen las condiciones que el compilador no puede comprobar. Se lo promete al compilador, y a quien use la función sin saber qué hay dentro.
7. Cuando algo la espera con `.await` o la lanza un ejecutor. Llamarla solo la prepara.
8. Medir, con `--release` y con datos parecidos a los de verdad. La mitad de las veces la lenta es otra.

---

[Etapa 5](../README.md) · [Ver los ocho itinerarios](../nivel-15/README.md)
