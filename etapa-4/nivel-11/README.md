# Nivel 11 · Rust avanzado

[Libro](../../README.md) · [Etapa 4](../README.md) · [Mapa editorial](../../MAPA.md) · [Empezar el capítulo 1](01.md)

Hasta ahora el compilador te ha protegido. En este nivel miras cómo lo hace, y aprendes a construir esa misma protección para otras personas: tipos que no dejan usar mal una biblioteca, macros que explican sus errores y pequeñas zonas `unsafe` con una justificación que se puede leer.

La palabra del nivel es **contrato**. Un trait, un tiempo de vida, un `unsafe` y un número de versión son cuatro maneras de prometer algo.

## Qué necesitas saber al entrar

1. ¿Qué diferencia hay entre `T: Display` y `dyn Display`?
2. ¿Qué garantiza `&mut T` que no garantiza `&T`?
3. ¿Para qué sirven `Send` y `Sync`?
4. ¿Qué hace `drop` y cuándo se ejecuta?

**Respuestas.** 1. El primero se resuelve al compilar, con una copia por tipo. El segundo, al ejecutar, con una tabla de métodos. 2. Que nadie más accede mientras tanto. 3. Para decir qué puede pasar a otro hilo y qué se puede compartir entre hilos. 4. Limpia un valor al terminar su vida. Si has fallado dos o más, el [repaso de entrada](../inicio/README.md) recupera lo mínimo.

## Qué sabrás al salir

Diseñar una biblioteca genérica, escribir un `derive`, encerrar `unsafe` en un módulo pequeño y justificar cada bloque. Lo demostrarás con `historial`, una colección que guarda las últimas N muestras sin pedir memoria y las resume con su propia macro.

## Índice

### Tipos que prometen

- [1. Traits a fondo](01.md) · ¿Por qué no puedo implementar ese trait aquí?
- [2. Cálculo en compilación](02.md) · ¿Qué puedo resolver antes de ejecutar?
- [3. Tiempos de vida avanzados](03.md) · ¿Por qué este préstamo sí encaja?
- [4. Tipos que guardan un protocolo](04.md) · ¿Puede no compilar un uso incorrecto?
- [5. Tamaño y forma de los tipos](05.md) · ¿Cuánto ocupa un valor y por qué?

### Código que escribe código

- [6. Macros declarativas](06.md) · ¿Cuándo una función no basta?
- [7. Macros procedimentales](07.md) · ¿Cómo escribe código un `derive`?

### Donde el compilador no llega

- [8. El contrato de unsafe](08.md) · ¿Quién promete lo que Rust no comprueba?
- [9. Construir un Vec](09.md) · ¿Cómo se gana una abstracción segura?
- [10. Mutabilidad interior y orden de memoria](10.md) · ¿Qué ve otro hilo y cuándo?

### Entregarlo

- [11. Diseñar una API duradera](11.md) · ¿Qué no podré cambiar mañana?
- [12. Proyecto · Colección propia](12.md) · ¿Puedo justificar cada línea `unsafe`?
- [13. Evaluación del nivel](13.md)

## Preparar el taller

```powershell
Set-Location X:\rust\etapa-4\nivel-11
$destino = Join-Path $HOME ("rust-nivel-11-" + [guid]::NewGuid().ToString())
New-Item -ItemType Directory -Path $destino
Copy-Item -Path Cargo.toml,Cargo.lock,.gitignore,historial,historial-derive,taller,taller-macros -Destination $destino -Recurse
Set-Location -LiteralPath $destino
New-Item -ItemType File -Path taller\examples\prueba.rs
code .
```

Si el libro está en otra carpeta, cambia la primera línea. Los programas cortos van en `taller\examples\prueba.rs` y se ejecutan con `cargo run --quiet -p taller --example prueba`. Cuando un fragmento use un tipo del experimento del capítulo, copia también su definición.

Hace falta **Rust 1.101** o posterior: `rustup update stable`. A partir del capítulo 8 usarás Miri, que necesita la versión *nightly*. Se instala al lado y no cambia la tuya:

```powershell
rustup toolchain install nightly --component miri
cargo test --workspace
cargo +nightly miri test -p historial --lib
```

La primera vez, Miri prepara su propia biblioteca estándar y tarda un minuto.

## Cómo estudiar este nivel

* **Provoca los errores.** En este nivel el mensaje del compilador es la mitad de la explicación.
* **Escribe la justificación antes que el `unsafe`.** Si no te sale la frase, no hay bloque.
* **Pasa todo por Miri**, también lo que crees que está bien. Sobre todo eso.
* **Dos o tres sesiones** para los capítulos 3, 8, 9 y 10. No tienen prisa.
* **No lo apliques todo mañana.** La mayoría de los programas no necesita estados en el tipo, macros propias ni `unsafe`. Saber cuándo no usarlos también se evalúa.

## Chuleta de garantías

| Quiero que… | Herramienta | Capítulo |
|---|---|---|
| Un tipo ajeno tenga un método nuevo | Trait de extensión | [1](01.md) |
| Los tamaños encajen | Genéricos constantes | [2](02.md) |
| Una regla se compruebe al compilar | `const { assert!(…) }` | [2](02.md) |
| No se llame a algo fuera de orden | Estados en el tipo | [4](04.md) |
| Nadie más implemente mi trait | Trait sellado | [4](04.md) |
| Un enum pueda crecer | `#[non_exhaustive]` | [11](11.md) |
| Un tipo siga siendo `Send` | `cumple::<T>()` en una constante | [11](11.md) |

## Chuleta de órdenes de memoria

| Situación | Orden |
|---|---|
| Contar | `Relaxed` |
| Avisar de que algo está listo | `store(…, Release)` y `load(Acquire)` |
| Tomar y soltar un cerrojo | `Acquire` y `Release` |
| No sabes explicar cuál | Usa `Mutex` |

## Errores que verás aquí

| Código | Qué dice | Capítulo |
|---|---|---|
| E0080 | Un cálculo de compilación entró en pánico | [2](02.md) |
| E0117 | Trait y tipo ajenos | [1](01.md) |
| E0119 | Dos implementaciones chocan | [1](01.md) |
| E0133 | Falta un bloque `unsafe` | [8](08.md) |
| E0277 | Falta un trait, a menudo `Send`, `Sync` o `Sized` | [5](05.md), [10](10.md) |
| E0392 | Un parámetro que no se usa | [4](04.md) |
| E0521 | Un préstamo escapa de un cierre | [3](03.md) |
| E0599 | El método existe en otro estado | [4](04.md) |

## Glosario del nivel

| Término | En pocas palabras | Capítulo |
|---|---|---|
| Alineación | Las direcciones en las que puede empezar un tipo | [5](05.md) |
| Coherencia | Una sola implementación por trait y tipo | [1](01.md) |
| Comportamiento indefinido | El compilador ya no garantiza nada | [8](08.md) |
| Higiene | Los nombres de una macro no chocan con los tuyos | [6](06.md) |
| Implementación general | Un `impl` para todos los tipos que cumplan algo | [1](01.md) |
| Invariante (de un tipo) | Frase que siempre es cierta entre llamadas | [9](09.md) |
| Invariante (en varianza) | El tiempo de vida tiene que ser exacto | [3](03.md) |
| Nicho | Patrón de bits imposible que se aprovecha | [5](05.md) |
| Puntero ancho | Dirección más longitud o tabla de métodos | [5](05.md) |
| Sólida | Biblioteca con la que no se puede provocar UB desde código seguro | [8](08.md) |
| Varianza | Si se puede acortar un préstamo que va dentro de otro tipo | [3](03.md) |

---

[Etapa 4](../README.md) · [Empezar el capítulo 1](01.md) · [Nivel siguiente](../nivel-12/README.md)
