# Nivel 4 · Modelado de datos

[Libro](../../README.md) · [Etapa 2](../README.md) · [Mapa editorial](../../MAPA.md) · [Empezar el capítulo 1](01.md)

Hasta ahora has hablado con la computadora en su idioma: números, textos, listas. En este nivel le enseñas el tuyo. Le explicas qué es un producto, qué estados puede tener un pedido y qué cantidades no existen. A cambio, ella empieza a corregirte cuando dices un disparate.

Es el nivel en el que mucha gente se enamora de Rust. El compilador deja de ser un vigilante y pasa a ser un compañero que se lee todo tu programa cada vez que cambias algo.

## Qué necesitas saber al entrar

Deberías manejar funciones, préstamos, vectores y textos. Si vienes de la etapa 1, contesta a esta prueba. Si empiezas por este tomo, haz antes el [repaso de entrada](../inicio/README.md).

1. ¿Qué diferencia hay entre recibir `&str`, `&mut String` y `String`?
2. ¿Por qué no compila `let r = &lista[0]; lista.push(4); println!("{r}");`?
3. ¿Qué devuelve `"8".parse::<u32>()`?
4. ¿Qué le pasa a `a` tras `let b = a;` si es un `Vec`? ¿Y si es un `u32`?

**Respuestas.** 1. Mirar, modificar y quedárselo. 2. `push` podría mudar la lista mientras `r` la mira. 3. `Ok(8)`. 4. El vector se mueve y `a` ya no vale. El número se copia. Con dos fallos o más, pasa por el [repaso de entrada](../inicio/README.md).

## Qué sabrás al salir

Diseñar tipos que describen un problema, tratar la ausencia y los errores sin sobresaltos y proteger reglas para que nadie pueda romperlas. Lo demostrarás con un inventario que se maneja desde la terminal y aguanta cualquier cosa que le escribas.

## Índice

### Crear tipos

- [1. Structs](01.md) · ¿Cómo reúno lo que va junto?
- [2. Métodos](02.md) · ¿Qué puede hacer cada tipo?
- [3. Comportamientos derivados](03.md) · ¿Por qué no puedo imprimir mi tipo?
- [4. Enums con datos](04.md) · ¿Cómo digo «una de estas opciones»?
- [5. Patrones](05.md) · ¿Cómo me obliga Rust a no olvidar un caso?

### Lo que falta y lo que falla

- [6. Option](06.md) · ¿Qué reemplaza al valor nulo?
- [7. Result](07.md) · ¿Detengo el programa o devuelvo el error?
- [8. Errores propios](08.md) · ¿Cómo explico qué falló?

### Proteger las reglas

- [9. Módulos y reglas protegidas](09.md) · ¿Cómo impido un estado imposible?

### Demostrarlo

- [10. Proyecto · Inventario](10.md) · ¿Resiste una entrada incorrecta?
- [11. Evaluación del nivel](11.md)

## Preparar el taller

Lee el original y rompe una copia.

```powershell
Set-Location X:\rust\etapa-2\nivel-4
$destino = Join-Path $HOME ("rust-nivel-4-" + [guid]::NewGuid().ToString())
New-Item -ItemType Directory -Path $destino
Copy-Item -Path Cargo.toml,Cargo.lock,src,examples,tests -Destination $destino -Recurse
Set-Location -LiteralPath $destino
New-Item -ItemType File -Path examples\prueba.rs
code .
```

Si el libro está en otra carpeta, cambia la primera línea. Los programas cortos van en `examples\prueba.rs` y se ejecutan con `cargo run --quiet --example prueba`. Los fragmentos sin `fn main()` se escriben dentro de una. Cuando un fragmento use un tipo del experimento del capítulo, copia también su definición.

```powershell
cargo run --quiet
cargo test
cargo clippy --all-targets -- -D warnings
```

La primera orden abre el inventario del capítulo 10. La segunda ejecuta sus siete pruebas. La tercera busca advertencias.

## Cómo estudiar este nivel

* **Diseña antes de teclear.** Escribe en papel las «y» y las «o» del problema. Los structs y los enums salen solos.
* **Rompe los `match` a propósito.** Añade una variante a cualquier enum del capítulo y sigue los errores hasta que vuelva a compilar.
* **Pregúntate qué valores absurdos permite tu tipo.** Si encuentras uno, rediseña.
* **Una sesión por capítulo**, y dos para el 5, el 7 y el 9.

## Chuleta de modelado

| Quieres decir | Escribe |
|---|---|
| Tiene esto **y** esto | `struct` con campos |
| Es esto **o** esto | `enum` |
| Puede no haber | `Option<T>` |
| Puede salir mal | `Result<T, E>` |
| Un número con reglas | `struct Nombre(u32)` con el campo privado |
| Que se pueda mostrar para depurar | `#[derive(Debug)]` |
| Que se pueda comparar | `#[derive(PartialEq)]` |

| Tienes un `Option` y quieres | Escribe |
|---|---|
| Un repuesto | `unwrap_or(x)` |
| Salir si no hay | `?` o `let else` |
| Transformar lo de dentro | `map` |
| Convertirlo en `Result` | `ok_or(error)` |

## Errores del compilador que verás aquí

| Código | Qué dice | Capítulo |
|---|---|---|
| E0004 | Falta un caso en el `match` | [5](05.md) |
| E0063 | Falta un campo al crear | [1](01.md) |
| E0204 | Ese tipo no puede ser `Copy` | [3](03.md) |
| E0277 | Al tipo le falta una capacidad | [3](03.md), [7](07.md) y [8](08.md) |
| E0369 | Esa operación no existe para el tipo | [6](06.md) |
| E0451, E0616 | El campo es privado | [9](09.md) |
| E0594 | Escribes a través de `&self` | [2](02.md) |
| E0609 | El campo no existe | [1](01.md) y [4](04.md) |

## Glosario del nivel

| Término | En pocas palabras | Capítulo |
|---|---|---|
| Campo | Casilla con nombre de un struct | [1](01.md) |
| Constructor validado | Función que solo crea valores correctos | [9](09.md) |
| Derivar | Pedir al compilador que escriba un comportamiento obvio | [3](03.md) |
| Enum | Tipo con una lista cerrada de posibilidades | [4](04.md) |
| Exhaustivo | Que cubre todos los casos | [5](05.md) |
| Función asociada | Función de un tipo que no recibe `self` | [2](02.md) |
| Guarda | Condición añadida a un patrón | [5](05.md) |
| Método | Función de un tipo que recibe `self` | [2](02.md) |
| Módulo | Zona con nombre que decide qué enseña | [9](09.md) |
| *Newtype* | Struct de un solo dato para darle identidad | [1](01.md) y [9](09.md) |
| Pánico | Parada por un fallo de programación | [7](07.md) |
| Patrón | Dibujo de la forma de un valor, con nombres en los huecos | [5](05.md) |
| Struct | Tipo que reúne varios datos | [1](01.md) |
| Trait | Capacidad que un tipo puede tener | [3](03.md) |
| Variante | Cada posibilidad de un enum | [4](04.md) |

---

[Etapa 2](../README.md) · [Repaso de entrada](../inicio/README.md) · [Empezar el capítulo 1](01.md)
