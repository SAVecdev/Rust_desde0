# Nivel 3 · Propiedad y memoria

[Libro](../../README.md) · [Etapa 1](../README.md) · [Mapa editorial](../../MAPA.md) · [Empezar el capítulo 1](01.md)

Escribes tu nombre en un papel y se lo das a otra persona. ¿Lo tienes todavía? ¿Y si solo se lo enseñas? ¿Y si dejas que lo corrija? Un programa se hace esas mismas preguntas con cada dato, miles de veces por segundo. Rust es especial porque las responde **antes** de ejecutar.

Este es el nivel que da a Rust su fama de difícil. La dificultad es real, pero está concentrada en pocas ideas: un dueño, muchos que miran, uno que cambia. Aquí las verás de una en una, provocando cada error a propósito.

## Qué necesitas saber al entrar

Deberías poder escribir funciones, decisiones y bucles con números y arreglos. Compruébalo con esta prueba.

1. ¿Qué devuelve `fn doble(n: u32) -> u32 { n * 2 }` y por qué no lleva punto y coma?
2. ¿Qué diferencia hay entre `Some(0)` y `None`?
3. Tras `let mut a = 5; let b = a; a += 1;`, ¿cuánto vale `b`?
4. ¿Qué hace `for (i, v) in datos.iter().enumerate()`?

**Respuestas.** 1. El doble. La última expresión es el resultado. 2. Hay un dato que vale cero frente a no hay dato. 3. Cinco, porque se copió. 4. Recorre los datos con su posición. Si has fallado dos o más, repasa los capítulos [6](../nivel-2/06.md), [7](../nivel-2/07.md) y [9](../nivel-2/09.md) del nivel 2.

## Qué sabrás al salir

Podrás decir quién posee cada dato en cualquier línea, prestar sin copiar y corregir los errores del comprobador de préstamos con un método. Lo demostrarás con un separador de palabras que analiza un texto sin copiar ninguna letra.

## Índice

### Quién tiene el dato

- [1. Pila y montículo](01.md) · ¿Por qué no todo se guarda en el mismo sitio?
- [2. Un dueño para cada dato](02.md) · ¿Quién limpia la memoria y cuándo?
- [3. Mover, copiar y clonar](03.md) · ¿Por qué ha dejado de existir mi variable?

### Prestar

- [4. Préstamos compartidos](04.md) · ¿Cómo miro un dato sin quedármelo?
- [5. Préstamos exclusivos](05.md) · ¿Por qué solo uno puede escribir?

### Trabajar con muchos datos

- [6. Vectores: listas que crecen](06.md) · ¿Qué ocurre cuando falta sitio?
- [7. Rebanadas y &str](07.md) · ¿Cómo señalo solo un trozo?

### Dominar las reglas

- [8. Cuánto vive una referencia](08.md) · ¿Por qué no puedo devolver ese préstamo?
- [9. Dialogar con el comprobador de préstamos](09.md) · ¿Reorganizo, presto o clono?

### Demostrarlo

- [10. Proyecto · Separador de palabras](10.md) · ¿Cómo analizo un texto entero sin copiar ni una letra?
- [11. Evaluación del nivel y cierre de la etapa 1](11.md)

## Preparar el taller

Trabaja como en el nivel 2: lees el original y rompes una copia.

```powershell
Set-Location X:\rust\etapa-1\nivel-3
$destino = Join-Path $HOME ("rust-nivel-3-" + [guid]::NewGuid().ToString())
New-Item -ItemType Directory -Path $destino
Copy-Item -Path Cargo.toml,Cargo.lock,src,examples,tests -Destination $destino -Recurse
Set-Location -LiteralPath $destino
New-Item -ItemType File -Path examples\prueba.rs
code .
```

Si descargaste el libro en otra carpeta, cambia la ruta de la primera línea. Los programas cortos van en `examples\prueba.rs` y se ejecutan con `cargo run --quiet --example prueba`. Los fragmentos sin `fn main()` se escriben dentro de una.

```powershell
cargo run --quiet
cargo test
cargo clippy --all-targets -- -D warnings
```

La primera orden abre el proyecto del capítulo 10. La segunda ejecuta sus cinco pruebas. La tercera busca advertencias.

## Cómo estudiar este nivel

* **Dibuja.** Casi todas las dudas se resuelven con dos columnas, pila y montículo, y una flecha.
* **Predice el error, no solo la salida.** Antes de compilar, di qué línea fallará y por qué.
* **Lee el mensaje entero.** En este nivel los mensajes son largos porque cuentan una historia: dónde nació el préstamo, dónde chocó y dónde se usó por última vez.
* **No corras.** Una sesión por capítulo, y dos para el 5, el 8 y el 9.

## Chuleta de propiedad

| Escribes | Significa | El original después |
|---|---|---|
| `f(x)` con un número | Le das una copia | Sigue valiendo |
| `f(x)` con un `String` o un `Vec` | Se lo regalas | Ya no vale |
| `f(&x)` | Se lo dejas mirar | Sigue valiendo |
| `f(&mut x)` | Le dejas cambiarlo | Sigue, quizá cambiado |
| `f(x.clone())` | Le das un duplicado | Sigue valiendo |

| Dueño | Vista para mirar | Vista para cambiar |
|---|---|---|
| `String` | `&str` | `&mut String` |
| `Vec<T>` | `&[T]` | `&mut Vec<T>` si crece, `&mut [T]` si no |
| `[T; N]` | `&[T]` | `&mut [T]` |

Los códigos de error de este nivel están reunidos en la [tabla del capítulo 9](09.md).

## Glosario del nivel

| Término | En pocas palabras | Capítulo |
|---|---|---|
| Ámbito | Zona donde vive un nombre. Al cerrarse, se libera lo que posee | [2](02.md) |
| Capacidad | Elementos que caben sin mudarse | [6](06.md) |
| Clonar | Duplicar también lo que hay en el montículo | [3](03.md) |
| Comprobador de préstamos | Parte del compilador que vigila las referencias | [9](09.md) |
| Copiar | Duplicar un dato simple al asignarlo | [3](03.md) |
| Desreferenciar | Llegar al dato desde su referencia, con `*` | [4](04.md) |
| Dueño | Quien libera el dato al marcharse | [2](02.md) |
| Elisión | Tiempos de vida que Rust escribe por ti | [8](08.md) |
| Marco | Tarjeta de una llamada en la pila | [1](01.md) |
| Montículo o *heap* | Memoria para datos de tamaño variable | [1](01.md) |
| Mover | Cambiar de dueño sin duplicar | [3](03.md) |
| Pila o *stack* | Memoria de las llamadas en curso | [1](01.md) |
| Préstamo | Permiso temporal para usar un dato ajeno | [4](04.md) |
| Puntero | Dirección de un dato en la memoria | [1](01.md) |
| Rebanada o *slice* | Vista de un trozo seguido de datos | [7](07.md) |
| Referencia colgante | Dirección de algo que ya no existe | [8](08.md) |
| Tiempo de vida | Tramo del programa en que un préstamo es válido | [8](08.md) |

---

[Nivel anterior](../nivel-2/README.md) · [Etapa 1](../README.md) · [Empezar el capítulo 1](01.md)
