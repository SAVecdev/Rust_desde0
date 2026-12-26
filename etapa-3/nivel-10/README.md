# Nivel 10 · Redes y backend

[Libro](../../README.md) · [Etapa 3](../README.md) · [Mapa editorial](../../MAPA.md) · [Empezar el capítulo 1](01.md)

Hasta ahora tus programas los usabas tú, en tu máquina. En este nivel los va a usar otra gente, a la vez, desde fuera, y alguno con mala idea. Verás qué viaja por el cable, guardarás datos que sobreviven y decidirás quién puede hacer qué.

Se empieza muy abajo, moviendo bytes a mano, y se sube piso a piso. No es por gusto. Cuando algo falle en el piso de arriba, y fallará, sabrás en cuál buscar.

## Qué necesitas saber al entrar

1. ¿Qué diferencia hay entre `join!` y `tokio::spawn`?
2. ¿Qué pasa con un futuro cuando vence su `timeout`?
3. ¿Dónde va un cálculo pesado en un programa asíncrono?
4. ¿Qué significa que una operación sea idempotente?

**Respuestas.** 1. El primero avanza dentro de la misma tarea. El segundo crea otra, que puede ir en otro hilo. 2. Se suelta donde estuviera. 3. En `spawn_blocking` o en `rayon`. 4. Que repetirla no cambia el resultado. Si has fallado dos o más, repasa los capítulos [3](../nivel-9/03.md), [4](../nivel-9/04.md), [5](../nivel-9/05.md) y [11](../nivel-9/11.md) del nivel 9.

## Qué sabrás al salir

Diseñar una API que se entiende sin preguntarte, guardar sus datos sin que se contradigan, reconocer a quien entra, aguantar a los servicios que fallan y publicarlo sin cortar a nadie. Lo demostrarás con la API de una biblioteca que resiste a ocho personas pidiendo a la vez el último ejemplar.

## Índice

### El cable

- [1. De un cable a un socket](01.md) · ¿Qué pasa entre pulsar Intro y ver la página?
- [2. Diseñar un protocolo](02.md) · ¿Dónde acaba un mensaje?
- [3. HTTP desde cero](03.md) · ¿Qué se dicen un navegador y un servidor?

### El servicio

- [4. Un servicio con axum](04.md) · ¿Cómo convierto funciones en una API?
- [5. SQL y el modelo relacional](05.md) · ¿Cómo se guardan los datos sin repetirlos?
- [6. Rust y la base de datos](06.md) · ¿Qué pasa si falla la segunda escritura?

### El mundo

- [7. Llamar a otros servicios](07.md) · ¿Se puede repetir sin cobrar dos veces?
- [8. Identidad y seguridad](08.md) · ¿Quién eres y qué puedes hacer?
- [9. Capas y observación](09.md) · ¿Dónde pongo lo que afecta a todo?
- [10. Tiempo real y gRPC](10.md) · ¿Y si el servidor quiere hablar primero?
- [11. Probar y desplegar](11.md) · ¿Cómo sé que funcionará allí?

### Demostrarlo

- [12. Proyecto · API de la biblioteca](12.md) · ¿Aguanta fuera de mi máquina?
- [13. Evaluación del nivel](13.md)

## Preparar el taller

```powershell
Set-Location X:\rust\etapa-3\nivel-10
$destino = Join-Path $HOME ("rust-nivel-10-" + [guid]::NewGuid().ToString())
New-Item -ItemType Directory -Path $destino
Copy-Item -Path Cargo.toml,Cargo.lock,.gitignore,build.rs,src,examples,tests,migraciones,datos,Dockerfile,.dockerignore -Destination $destino -Recurse
Set-Location -LiteralPath $destino
New-Item -ItemType File -Path examples\prueba.rs
code .
```

Si el libro está en otra carpeta, cambia la primera línea. La primera compilación descarga bastantes bibliotecas y tarda unos minutos. Las siguientes, segundos.

```powershell
cargo test
cargo run --quiet --example sql -- "SELECT titulo FROM libros"
```

> SQLite se compila desde C. Con las herramientas de Visual Studio del capítulo inicial ya tienes el compilador. Si ves «failed to run custom build command for `libsqlite3-sys`», vuelve a ese paso.

No necesitas instalar ninguna base de datos ni Docker. Todos los ejemplos usan un puerto libre de tu propia máquina. Si Windows pregunta por el cortafuegos, puedes decir que no: nadie de fuera tiene que entrar.

## Cómo estudiar este nivel

* **Mira lo que viaja.** Cuando algo no funcione, imprime la petición y la respuesta enteras antes de tocar código.
* **Pregunta siempre «¿y si lo manda alguien con mala idea?».** Cada dato que entra necesita un tamaño, una forma y un dueño.
* **El capítulo 5 se hace en la consola**, no leyendo. Escribe cada consulta y cámbiala.
* **Los capítulos 6 y 8** piden dos sesiones. El 10 se puede leer por encima y volver cuando haga falta.

## ¿Qué herramienta uso?

| Quiero… | Herramienta | Capítulo |
|---|---|---|
| Mover bytes entre dos programas | `TcpListener`, `TcpStream` | [1](01.md) |
| Cortar un río en mensajes | `LengthDelimitedCodec`, `LinesCodec` | [2](02.md) |
| Ofrecer una API | axum | [4](04.md) |
| Guardar datos con relaciones | SQLite o PostgreSQL | [5](05.md) |
| Consultar desde Rust | SQLx, siempre con `bind` | [6](06.md) |
| Varios cambios, todos o ninguno | Transacción | [6](06.md) |
| Llamar a otra API | `reqwest`, con plazo | [7](07.md) |
| Guardar contraseñas | Argon2 en `spawn_blocking` | [8](08.md) |
| Algo en todas las rutas | Capas de `tower-http` | [9](09.md) |
| Avisar al navegador | SSE | [10](10.md) |
| Conversar con el navegador | WebSocket | [10](10.md) |
| Probar sin abrir puertos | `oneshot` | [4](04.md), [11](11.md) |

## Errores que verás aquí

| Código o mensaje | Qué dice | Capítulo |
|---|---|---|
| `AddrInUse` | Ese puerto ya tiene dueño | [1](01.md) |
| `ConnectionRefused` | Ahí no escucha nadie | [1](01.md) |
| `UnexpectedEof` | Se ha cortado a mitad de un mensaje | [2](02.md) |
| «the trait `Handler<_, _>` is not implemented» | Un argumento que axum no sabe sacar | [4](04.md) |
| «FOREIGN KEY constraint failed» | Señalas algo que no existe | [5](05.md) |
| «dynamic SQL strings should be audited» | Consulta fabricada con texto | [6](06.md) |
| «pool timed out» | Nadie devuelve la conexión | [6](06.md) |
| «database is locked» | Dos escrituras que no se pusieron en fila | [6](06.md), [12](12.md) |

## Glosario del nivel

| Término | En pocas palabras | Capítulo |
|---|---|---|
| Autenticar, autorizar | Saber quién eres, decidir si puedes | [8](08.md) |
| Capa, *middleware* | Lo que envuelve a todas las rutas | [9](09.md) |
| Clave ajena | Columna que señala una fila de otra tabla | [5](05.md) |
| Clave de idempotencia | Identifica la intención, no el intento | [7](07.md) |
| Cortacircuitos | Dejar de llamar a quien está caído | [7](07.md) |
| DNS | La guía que traduce nombres a direcciones | [1](01.md) |
| Extractor | Argumento que axum saca de la petición | [4](04.md) |
| Huella | Resultado que no se puede deshacer | [8](08.md) |
| Índice | Lista ordenada para encontrar sin recorrer | [5](05.md) |
| Inyección de SQL | Un dato que se convierte en orden | [6](06.md) |
| Migración | Paso de una forma de las tablas a la siguiente | [6](06.md) |
| Protocolo | Acuerdo sobre qué bytes y qué significan | [2](02.md) |
| Puerto | Un programa dentro de una máquina | [1](01.md) |
| Reserva de conexiones | Conexiones abiertas que se prestan | [6](06.md) |
| Sal | Azar que hace distintas dos huellas iguales | [8](08.md) |
| Socket | El enchufe entre tu programa y la red | [1](01.md) |
| SSE | Respuesta HTTP que no termina | [10](10.md) |
| Transacción | Todo o nada | [6](06.md) |

---

[Nivel anterior](../nivel-9/README.md) · [Etapa 3](../README.md) · [Empezar el capítulo 1](01.md)
