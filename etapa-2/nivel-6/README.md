# Nivel 6 · Ingeniería de software

[Libro](../../README.md) · [Etapa 2](../README.md) · [Mapa editorial](../../MAPA.md) · [Empezar el capítulo 1](01.md)

Sabes escribir buenos programas. Este nivel trata de todo lo que hay **alrededor**: repartirlos en archivos, apoyarte en código ajeno, no perder datos si se va la luz, explicar los errores, probar lo que no se te ocurrió y entregarlo a otras personas.

Es un nivel distinto. Hay menos lenguaje nuevo y más decisiones. Muchas no tienen una respuesta única, así que fíjate sobre todo en los **motivos**.

## Qué necesitas saber al entrar

1. ¿Para qué sirve implementar `From` entre dos errores?
2. ¿Qué hace `v.iter().filter(…).sum()`?
3. ¿Qué diferencia hay entre `pub` y no poner nada?
4. ¿Cuándo se ejecuta `drop`?

**Respuestas.** 1. Para que `?` convierta uno en otro. 2. Suma los elementos que cumplen una condición. 3. Sin nada, solo lo ve su módulo y los que contiene. 4. Al terminar la vida del valor. Si has fallado dos o más, repasa los capítulos [3](../nivel-5/03.md), [6](../nivel-5/06.md) y [9](../nivel-5/09.md) del nivel 5 y el [9](../nivel-4/09.md) del nivel 4.

## Qué sabrás al salir

Mantener un proyecto que otra persona pueda instalar, entender, comprobar y ampliar. Lo demostrarás con `gastos`, un cuaderno de gastos para la terminal con cuatro tipos de prueba, formato con versiones y escritura segura.

## Índice

### Organizar

- [1. Biblioteca y ejecutable](01.md) · ¿Qué parte de mi código es pública?
- [2. Dependencias](02.md) · ¿En quién estoy confiando?
- [3. Espacios de trabajo](03.md) · ¿Cómo comparten reglas varios paquetes?

### Hablar con el exterior

- [4. Archivos y rutas](04.md) · ¿Qué ocurre si el disco falla a mitad?
- [5. Programas de terminal](05.md) · ¿Cómo se combina con otras herramientas?
- [6. Guardar datos estructurados](06.md) · ¿Cómo leo mañana lo que guardé hoy?

### Ganarse la confianza

- [7. Errores en proyectos reales](07.md) · ¿Qué necesita saber quien los recibe?
- [8. Pruebas a fondo](08.md) · ¿Qué comportamiento falta demostrar?
- [9. Documentar](09.md) · ¿Qué preguntará quien lo use?

### Entregar

- [10. Colaborar y automatizar](10.md) · ¿Cómo evito romper lo de otros?
- [11. Publicar](11.md) · ¿Qué prometo con un número de versión?

### Demostrarlo

- [12. Proyecto · Gestor de gastos](12.md) · ¿Podría mantenerlo otra persona?
- [13. Evaluación del nivel](13.md)

## Preparar el taller

```powershell
Set-Location X:\rust\etapa-2\nivel-6
$destino = Join-Path $HOME ("rust-nivel-6-" + [guid]::NewGuid().ToString())
New-Item -ItemType Directory -Path $destino
Copy-Item -Path Cargo.toml,Cargo.lock,.gitignore,gastos,taller,plantillas -Destination $destino -Recurse
Set-Location -LiteralPath $destino
New-Item -ItemType File -Path taller\examples\prueba.rs
code .
```

Si el libro está en otra carpeta, cambia la primera línea. Aquí hay **dos** paquetes:

| Paquete | Qué es | Cómo se usa |
|---|---|---|
| `gastos` | El proyecto del nivel | `cargo run --quiet -p gastos -- lista` |
| `taller` | Los programas cortos | `cargo run --quiet -p taller --example prueba` |

La primera compilación descarga unas cuantas bibliotecas y tarda. Necesitas conexión solo esa vez. Comprueba que todo está en orden:

```powershell
cargo test --workspace
```

## Cómo estudiar este nivel

* **Usa `gastos` de verdad** durante una semana. Las molestias que encuentres son mejores ejercicios que los del libro.
* **Aplica cada capítulo a algo tuyo.** Un programa pequeño que ya tengas: pártelo, dale argumentos, escríbele un `README`.
* **Los capítulos 2, 3, 10 y 11** se leen de un tirón. **Los capítulos 4, 6, 7 y 8** se trabajan, con dos sesiones.
* **Ten el proyecto abierto al lado.** Casi todo lo que se explica está en él.

## Chuleta de Cargo

| Quiero… | Orden |
|---|---|
| Añadir una dependencia | `cargo add nombre --features x` |
| Solo para pruebas | `cargo add nombre --dev` |
| Ver qué arrastra | `cargo tree` |
| Saber quién la trae | `cargo tree -i nombre` |
| Actualizar una | `cargo update -p nombre` |
| Leer su documentación | `cargo doc --open` |
| Trabajar con un paquete | `-p nombre` |
| Con todos | `--workspace` |
| Ver qué publicaría | `cargo package --list` |

## Chuleta de errores

| Situación | Herramienta |
|---|---|
| Biblioteca con casos distinguibles | `thiserror` y un enum |
| Programa que solo informa | `anyhow` |
| Añadir qué se intentaba | `.with_context(\|\| …)` |
| Cortar con un mensaje | `bail!`, `ensure!` |
| Ver la cadena entera | `{e:#}` |

## Errores que verás aquí

| Código | Qué dice | Capítulo |
|---|---|---|
| E0004 | Falta una variante, quizá nueva en la biblioteca | [11](11.md) |
| E0133 | Hace falta `unsafe` | [5](05.md) |
| E0432, E0433 | No se encuentra el crate o el módulo | [2](02.md) |
| E0583 | Falta el archivo de un módulo | [1](01.md) |
| E0599 | Falta importar un trait, como `Context` | [7](07.md) |
| E0603 | Un módulo o función es privado | [1](01.md) |

## Glosario del nivel

| Término | En pocas palabras | Capítulo |
|---|---|---|
| Búfer | Caja intermedia que evita viajes al disco | [4](04.md) |
| Código de salida | Número con que un programa dice cómo acabó | [5](05.md) |
| Contexto | Lo que se intentaba cuando algo falló | [7](07.md) |
| *Doctest* | Ejemplo de la documentación que se ejecuta | [9](09.md) |
| Espacio de trabajo | Familia de paquetes que comparten reglas | [3](03.md) |
| *Feature* | Interruptor de una biblioteca | [2](02.md) |
| Integración continua | Comprobar cada cambio en un equipo limpio | [10](10.md) |
| *Lint* | Consejo automático sobre el código | [3](03.md) |
| *Lockfile* | Foto exacta de las versiones usadas | [2](02.md) |
| Propiedad | Frase que se cumple para cualquier dato | [8](08.md) |
| Reexportar | Enseñar algo desde otro sitio con `pub use` | [1](01.md) |
| Rama | Línea de trabajo separada en Git | [10](10.md) |
| SemVer | Acuerdo sobre qué promete un número de versión | [2](02.md) |
| Serializar | Convertir un valor en texto o bytes | [6](06.md) |
| *Yank* | Desaconsejar una versión sin borrarla | [11](11.md) |

---

[Nivel anterior](../nivel-5/README.md) · [Etapa 2](../README.md) · [Empezar el capítulo 1](01.md)
