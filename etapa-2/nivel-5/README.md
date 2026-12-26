# Nivel 5 · Abstracciones y colecciones

[Libro](../../README.md) · [Etapa 2](../README.md) · [Mapa editorial](../../MAPA.md) · [Empezar el capítulo 1](01.md)

En el nivel 4 diste forma a los datos. Ahora vas a dar forma a los **comportamientos**: qué tienen en común dos tipos, cómo se pasa una pregunta como si fuera un dato y cómo se recorren un millón de elementos sin escribir un bucle.

Aquí se resuelven muchos misterios que llevas arrastrando: por qué `collect` necesita un tipo, qué son las barras de `|x|`, cómo sabe `?` convertir errores y qué hay detrás de `impl` y `dyn`.

## Qué necesitas saber al entrar

1. ¿Qué diferencia hay entre `&self` y `self`?
2. ¿Por qué `match` obliga a tratar todas las variantes?
3. ¿Qué hace `ok_or`?
4. ¿Para qué sirve que un campo sea privado?

**Respuestas.** 1. El primero mira y el segundo consume. 2. Para que una variante nueva no se olvide en silencio. 3. Convierte un `Option` en `Result`. 4. Para que solo su módulo pueda cambiarlo y una regla se cumpla siempre. Si has fallado dos o más, repasa los capítulos [2](../nivel-4/02.md), [5](../nivel-4/05.md), [7](../nivel-4/07.md) y [9](../nivel-4/09.md) del nivel 4.

## Qué sabrás al salir

Escribir código que sirve para muchos tipos, elegir la colección adecuada y procesar datos encadenando pasos. Lo demostrarás con el catálogo de una biblioteca que encuentra libros sin recorrerlos todos.

## Índice

### Lo que comparten los tipos

- [1. Traits](01.md) · ¿Qué tienen en común dos tipos distintos?
- [2. Genéricos](02.md) · ¿Cómo evito escribir lo mismo tres veces?
- [3. Traits de la biblioteca estándar](03.md) · ¿Por qué `?` sabe convertir errores?
- [4. Referencias dentro de tipos](04.md) · ¿Cuándo guarda un struct un préstamo?

### Procesar datos

- [5. Cierres](05.md) · ¿Cómo paso un comportamiento como dato?
- [6. Iteradores](06.md) · ¿Por qué no se ejecuta hasta que lo pido?
- [7. Texto a fondo](07.md) · ¿Cuántas letras tiene una palabra?
- [8. Mapas, conjuntos y colas](08.md) · ¿Qué colección responde más rápido?

### Cuando la propiedad se complica

- [9. Box, Deref y Drop](09.md) · ¿Cómo contiene un tipo a sí mismo?
- [10. Propiedad compartida](10.md) · ¿Y si hay varios dueños?
- [11. Objetos trait](11.md) · ¿Cómo mezclo tipos en una lista?

### Demostrarlo

- [12. Proyecto · Biblioteca con búsquedas](12.md) · ¿Qué abstracción se gana su sitio?
- [13. Evaluación del nivel](13.md)

## Preparar el taller

```powershell
Set-Location X:\rust\etapa-2\nivel-5
$destino = Join-Path $HOME ("rust-nivel-5-" + [guid]::NewGuid().ToString())
New-Item -ItemType Directory -Path $destino
Copy-Item -Path Cargo.toml,Cargo.lock,src,examples,tests -Destination $destino -Recurse
Set-Location -LiteralPath $destino
New-Item -ItemType File -Path examples\prueba.rs
code .
```

Si el libro está en otra carpeta, cambia la primera línea. Los programas cortos van en `examples\prueba.rs` y se ejecutan con `cargo run --quiet --example prueba`. Cuando un fragmento use un tipo del experimento del capítulo, copia también su definición.

```powershell
cargo run --quiet
cargo test
cargo clippy --all-targets -- -D warnings
```

La primera orden abre el catálogo del capítulo 12. La segunda ejecuta sus ocho pruebas.

## Cómo estudiar este nivel

* **Primero concreto, después abstracto.** Resuelve el problema con un tipo y luego pregúntate qué cambia.
* **Lee las firmas en voz alta.** `fn elegir(lista: &[T], cumple: impl Fn(&T) -> bool)` es una frase completa.
* **Mira la documentación.** `rustup doc --std` y busca `Iterator` o `HashMap`. Ya puedes leerla entera.
* **Dos sesiones** para los capítulos 3, 6, 9 y 10. El 4 y el 11 se entienden mejor en la segunda lectura.

## Chuleta de traits

| Quieres que tu tipo… | Firma | Cómo |
|---|---|---|
| Se muestre al público | `Display` | A mano |
| Se lea de un texto | `FromStr` | A mano |
| Se cree a partir de otro, siempre | `From` | A mano |
| Sea un error | `Debug`, `Display`, `Error` | Lo primero, derivado |
| Se ordene | `PartialOrd`, `Ord`, con `PartialEq`, `Eq` | Derivado |
| Sea clave de un mapa | `PartialEq`, `Eq`, `Hash` | Derivado |
| Se recorra | `Iterator` | A mano: solo `next` |
| Limpie al irse | `Drop` | A mano |

## Chuleta de colecciones

| Pregunta que harás | Colección |
|---|---|
| ¿Qué hay en la posición 7? ¿Cuál es el último? | `Vec` |
| ¿Qué valor tiene esta clave? | `HashMap` |
| ¿Y en orden, o entre dos claves? | `BTreeMap` |
| ¿Está o no está? | `HashSet` o `BTreeSet` |
| ¿Quién va primero en la cola? | `VecDeque` |

## Errores del compilador que verás aquí

| Código | Qué dice | Capítulo |
|---|---|---|
| E0038 | El trait no se puede usar con `dyn` | [11](11.md) |
| E0046 | Falta un método del contrato | [1](01.md) |
| E0072 | El tipo tendría tamaño infinito | [9](09.md) |
| E0106 | Falta un tiempo de vida | [4](04.md) |
| E0117 | Ni el trait ni el tipo son tuyos | [1](01.md) |
| E0277 | El tipo no cumple un trait | Casi todos |
| E0369 | Falta un límite en `T` | [2](02.md) |
| E0373 | Un cierre mira algo que va a morir | [5](05.md) |
| E0434 | Una `fn` no ve las variables de alrededor | [5](05.md) |

## Glosario del nivel

| Término | En pocas palabras | Capítulo |
|---|---|---|
| Adaptador | Paso que transforma un recorrido en otro | [6](06.md) |
| Capturar | Usar en un cierre una variable de fuera | [5](05.md) |
| Cierre o *closure* | Función sin nombre que recuerda su entorno | [5](05.md) |
| Consumidor | Paso que pide los elementos | [6](06.md) |
| Despacho dinámico | Decidir al ejecutar a qué función se llama | [11](11.md) |
| Genérico | Código con huecos para tipos | [2](02.md) |
| *Hash* | Número que resume un valor | [8](08.md) |
| Límite | Capacidad que se exige a un genérico | [2](02.md) |
| Método por defecto | Método que el trait regala | [1](01.md) |
| Monomorfización | Fabricar una copia por cada tipo usado | [2](02.md) |
| Mutabilidad interior | Cambiar algo a través de `&` | [10](10.md) |
| Objeto trait | Valor del que solo se conoce una capacidad | [11](11.md) |
| Pereza | No trabajar hasta que alguien pide | [6](06.md) |
| Puntero inteligente | Puntero que además es dueño o hace algo | [9](09.md) |
| Regla del huérfano | El trait o el tipo tiene que ser tuyo | [1](01.md) |
| Tipo asociado | Tipo que elige quien implementa el trait | [3](03.md) |
| Trait | Contrato que varios tipos pueden firmar | [1](01.md) |

---

[Nivel anterior](../nivel-4/README.md) · [Etapa 2](../README.md) · [Empezar el capítulo 1](01.md)
