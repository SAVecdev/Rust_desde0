# Introducción a Rust

Etapa 1 · Nivel 1 | [Libro](../../README.md) · [Etapa](../README.md) · [Mapa editorial](../../MAPA.md)

**[Comenzar por el capítulo 1](01.md)** · [Proyecto guiado](09.md) · [Código completo](presentacion/src/main.rs)

Al terminar podrás convertir un archivo de texto en un ejecutable, explicar un diagnóstico, conservar una versión con Git y construir una aplicación que conversa por la terminal. Este nivel parte de una pregunta concreta. ¿Qué puedes demostrar sobre tu programa antes de que alguien lo utilice?

## Entrada al nivel

Este nivel continúa donde lo dejó [Empieza aquí](../inicio/README.md): ya tienes Rust instalado y un programa en marcha, y ahora entenderás cada pieza. El [nivel 0](../nivel-0/README.md) ayuda mucho, pero también puedes entrar directamente si sabes abrir y guardar un archivo. Una carpeta organiza archivos. Una ruta indica cómo encontrarlos. La terminal recibe órdenes y muestra respuestas. El editor cambia el texto guardado. El compilador traduce ese texto y comprueba reglas. Un programa en ejecución puede recibir datos, calcular con ellos y devolver una salida.

Antes de continuar, intenta explicar qué diferencia hay entre el número 3 y el texto «3», qué esperas que ocurra si modificas un archivo después de crear el ejecutable y qué información te gustaría conservar si mañana una modificación rompe el programa. Los capítulos 1, 3 y 8 responden a estas preguntas. Si necesitas practicar rutas por primera vez, tienes un [laboratorio opcional de PowerShell](../nivel-0/06.md).

## Índice de lectura

1. [Por qué Rust pide pruebas antes de ejecutar](01.md) — Predicción de tres programas.
2. [Preparar y diagnosticar el entorno](02.md) — Inventario de herramientas.
3. [Tu primer ejecutable con rustc](03.md) — Saludo en dos versiones.
4. [Cómo organiza Cargo un proyecto](04.md) — Localizar el manifiesto.
5. [El editor como instrumento de investigación](05.md) — Editor frente al disco.
6. [Aprender a leer los errores](06.md) — Corrección de tres ejemplos.
7. [Qué cambia entre comprobar, compilar y ejecutar](07.md) — Comparación de ejecutables.
8. [Guardar la historia con Git y compartir con GitHub](08.md) — Tres versiones de un archivo.
9. [Proyecto · Una tarjeta de presentación interactiva](09.md) — Tres pruebas y casos de consola.
10. [Evaluación y soluciones razonadas](10.md) — Recibo y cuarto test.

## Organización de las prácticas

| Sesión | Capítulos | Qué debes conservar |
|---|---|---|
| 1 | 1 y 2 | Predicciones, versiones y carpeta del cuaderno |
| 2 | 3 y 4 | Saludo independiente y primer paquete ficha |
| 3 | 5 y 6 | Función coste y explicación de un error |
| 4 | 7 y 8 | Dos perfiles de la aplicación y dos commits locales |
| 5 | 9 | Tarjeta de presentación y pruebas |
| 6 | 10 | Recibo, evaluación y ampliación opcional |

Los bloques PowerShell se ejecutan en la terminal. Los bloques Rust se guardan en archivos con extensión `.rs`. Los bloques de texto muestran salidas o esquemas. Los ejemplos que solo contienen una expresión o una declaración se insertan dentro del programa indicado. Usa Windows y PowerShell para reproducir las rutas del libro. Al cambiar de sesión vuelve a la carpeta que indica el capítulo.

El cuaderno se crea en `$HOME\rust-nivel-1`. La carpeta del libro contiene las referencias. [saludo.rs](ejemplos/saludo.rs) y [entrada.rs](ejemplos/entrada.rs) son ejecutables independientes al compilarlos. [tipo.rs](ejemplos/tipo.rs), [cambio.rs](ejemplos/cambio.rs) y [mover.rs](ejemplos/mover.rs) son casos deliberadamente incorrectos para el capítulo 6. No forman parte del paquete de presentación.

## Ejecutar la solución incluida

```powershell
Set-Location X:\rust\etapa-1\nivel-1\presentacion
cargo test --offline
cargo run --offline --quiet
```

Escribe un nombre y pulsa Intro. Haz lo mismo con la meta. Puedes pulsar Intro en cualquiera de las dos preguntas para probar el valor predeterminado. El paquete usa la biblioteca estándar. Una vez instaladas las herramientas de construcción no necesita conexión para estas órdenes. GitHub es opcional.

## Chuleta del nivel

Imprímela o tenla abierta mientras practicas. Las órdenes de Cargo se ejecutan dentro de la carpeta del paquete.

| Quiero | Orden | Capítulo |
|---|---|---|
| Saber qué versión uso | `rustc --version` | [2](02.md) |
| Actualizar Rust | `rustup update` | [2](02.md) |
| Consultar la documentación | `rustup doc --std` | [2](02.md) |
| Compilar un archivo suelto | `rustc --edition=2024 archivo.rs` | [3](03.md) |
| Crear un proyecto | `cargo new nombre` | [4](04.md) |
| Ejecutar | `cargo run` | [4](04.md) |
| Elegir entre varios programas | `cargo run --bin nombre` | [4](04.md) |
| Dar formato | `cargo fmt` | [5](05.md) |
| Recibir consejos | `cargo clippy` | [5](05.md) |
| Entender un código de error | `rustc --explain E0308` | [6](06.md) |
| Comprobar rápido | `cargo check` | [7](07.md) |
| Construir para entregar | `cargo build --release` | [7](07.md) |
| Ver qué he cambiado | `git diff` | [8](08.md) |
| Registrar una versión | `git add` y `git commit` | [8](08.md) |
| Recuperar un archivo | `git restore archivo` | [8](08.md) |
| Ejecutar las pruebas | `cargo test` | [9](09.md) |

---

[Anterior · Soluciones del nivel 0](../nivel-0/09.md) · [Siguiente · Por qué Rust pide pruebas antes de ejecutar](01.md)
