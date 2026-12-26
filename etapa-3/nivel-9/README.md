# Nivel 9 · Programación asíncrona

[Libro](../../README.md) · [Etapa 3](../README.md) · [Mapa editorial](../../MAPA.md) · [Empezar el capítulo 1](01.md)

El nivel 8 repartía **trabajo** entre núcleos. Este se ocupa de lo contrario: programas que casi no trabajan porque están **esperando**. A la red, a un disco, a una persona. Con un solo hilo vas a atender a miles.

Es el nivel con más conceptos nuevos de la etapa. Casi todos salen de una sola idea, que un futuro es una receta y alguien tiene que cocinarla. Si te pierdes, vuelve a esa frase.

## Qué necesitas saber al entrar

1. ¿Qué pide `thread::spawn` a lo que recibe?
2. ¿Qué termina el `for` sobre un receptor?
3. ¿Qué es la contrapresión?
4. ¿Qué tres pasos tiene un cierre ordenado?

**Respuestas.** 1. `Send` y `'static`. 2. Que se suelte el último emisor. 3. Que el lento frene al rápido. 4. Dejar de aceptar, vaciar y esperar. Si has fallado dos o más, repasa los capítulos [1](../nivel-8/01.md), [3](../nivel-8/03.md) y [9](../nivel-8/09.md) del nivel 8.

## Qué sabrás al salir

Atender muchas esperas a la vez con pocos recursos, ponerles plazo, cancelarlas sin dejar nada a medias y explicar qué hace el ejecutor por debajo. Lo demostrarás con una cola de trabajos que se puede apagar en cualquier momento.

## Índice

### Empezar

- [1. Esperar no es trabajar](01.md) · ¿Por qué no abrir diez mil hilos?
- [2. `async` y `.await`](02.md) · ¿Por qué no ocurre nada al llamar?
- [3. Tareas](03.md) · ¿Quién se ocupa del resultado?

### Combinar

- [4. Combinar esperas](04.md) · ¿Qué termina primero?
- [5. Cancelar y cerrar](05.md) · ¿Qué queda a medias al cancelar?
- [6. Comunicar tareas](06.md) · ¿Cómo freno a quien va demasiado rápido?
- [7. Flujos de valores](07.md) · ¿Y si los datos llegan poco a poco?

### Entender

- [8. Traits y cierres asíncronos](08.md) · ¿Cómo abstraigo una operación que espera?
- [9. Qué hay debajo de un futuro](09.md) · ¿Quién despierta a la tarea?
- [10. Probar y observar](10.md) · ¿Dónde se quedó esperando?

### Demostrarlo

- [11. Proyecto · Cola de trabajos](11.md) · ¿Se pierde algo si se apaga?
- [12. Evaluación del nivel](12.md)

## Preparar el taller

```powershell
Set-Location X:\rust\etapa-3\nivel-9
$destino = Join-Path $HOME ("rust-nivel-9-" + [guid]::NewGuid().ToString())
New-Item -ItemType Directory -Path $destino
Copy-Item -Path Cargo.toml,Cargo.lock,.gitignore,src,examples,tests -Destination $destino -Recurse
Set-Location -LiteralPath $destino
New-Item -ItemType File -Path examples\prueba.rs
code .
```

Si el libro está en otra carpeta, cambia la primera línea. La primera compilación descarga bibliotecas y necesita conexión.

```powershell
cargo test
cargo run --quiet -- 30
```

## Cómo estudiar este nivel

* **Predice el tiempo**, no solo la salida. «¿100 o 200?» es la pregunta de este nivel.
* **Los avisos cuentan.** «Unused … that must be used» casi siempre es un `.await` olvidado.
* **En cada `.await`, dos preguntas**: ¿qué pasa si se corta aquí?, ¿tengo algún cerrojo cogido?
* **Los capítulos 4, 5 y 6** piden dos sesiones. **El 9** se puede leer dos veces: ahora y después del proyecto.

## ¿Qué herramienta uso?

| Quiero… | Herramienta | Capítulo |
|---|---|---|
| Unas pocas esperas fijas a la vez | `join!`, `try_join!` | [2](02.md), [4](04.md) |
| Muchas, y recoger los resultados | `JoinSet` | [3](03.md) |
| Muchas, con un máximo a la vez | `buffer_unordered(n)` | [7](07.md) |
| La primera que acabe | `select!` | [4](04.md) |
| No esperar eternamente | `timeout` | [4](04.md) |
| Avisar de que toca parar | `CancellationToken` | [5](05.md) |
| Encargar cosas a otra tarea | `mpsc` con límite | [6](06.md) |
| Recibir una respuesta | `oneshot` | [6](06.md) |
| Calcular algo pesado | `spawn_blocking` o `rayon` | [3](03.md) |
| Proteger un dato pequeño | `std::sync::Mutex`, sin `.await` dentro | [6](06.md) |

## Errores que verás aquí

| Código o mensaje | Qué dice | Capítulo |
|---|---|---|
| E0728 | `.await` fuera de algo `async` | [2](02.md) |
| E0373 | La tarea presta algo que puede desaparecer | [3](03.md) |
| «future cannot be sent between threads safely» | Algo no `Send` cruza un `.await` | [3](03.md), [6](06.md), [8](08.md) |
| E0277, «cannot be unpinned» | Falta fijar un futuro | [4](04.md), [9](09.md) |
| E0038 | `dyn` con métodos asíncronos | [8](08.md) |
| E0733 | Función asíncrona que se llama a sí misma | [8](08.md) |
| «there is no reactor running» | Tokio fuera de su ejecutor | [2](02.md) |

## Glosario del nivel

| Término | En pocas palabras | Capítulo |
|---|---|---|
| Actor | Tarea dueña de unos datos, a la que se pregunta | [6](06.md) |
| Al menos una vez | Puede repetirse, no puede perderse | [11](11.md) |
| Cancelar | Soltar un futuro antes de que acabe | [5](05.md) |
| Contrapresión | El lento frena al rápido | [6](06.md) |
| Despertador | Lo que avisa de que se puede seguir | [9](09.md) |
| Ejecutor | Quien hace avanzar los futuros | [2](02.md) |
| Espera exponencial | Cada reintento aguarda el doble | [11](11.md) |
| Flujo | Iterador cuyos valores llegan con el tiempo | [7](07.md) |
| Futuro | Trabajo pendiente que dará un valor | [2](02.md) |
| Idempotente | Que se puede repetir sin daño | [11](11.md) |
| Segura ante la cancelación | Que se puede cortar sin perder nada | [5](05.md) |
| Tarea | Futuro que avanza por su cuenta | [3](03.md) |
| Tramo | Contexto que agrupa sucesos del registro | [10](10.md) |

---

[Nivel anterior](../nivel-8/README.md) · [Etapa 3](../README.md) · [Empezar el capítulo 1](01.md)
