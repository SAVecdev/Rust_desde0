# Nivel 8 · Concurrencia y paralelismo

[Libro](../../README.md) · [Etapa 3](../README.md) · [Mapa editorial](../../MAPA.md) · [Empezar el capítulo 1](01.md)

Tu procesador tiene varios núcleos y tus programas usan uno. Este nivel pone a trabajar a los demás. Y con ellos llegan problemas nuevos, que no salen en cada ejecución, que no dan mensaje y que a veces solo aparecen en casa del cliente.

La buena noticia es que las reglas que ya conoces impiden los peores. La otra noticia es que **no los impiden todos**, y distinguir unos de otros es lo que vas a aprender.

## Qué necesitas saber al entrar

1. ¿Qué diferencia hay entre un cierre con `move` y sin él?
2. ¿Qué comprueba `RefCell` y cuándo?
3. ¿Cuándo se ejecuta el `drop` de un valor?
4. ¿Qué forma tiene de crecer un bucle dentro de otro?

**Respuestas.** 1. Con `move` se queda lo que usa; sin él, lo toma prestado. 2. Que muchos lean o uno escriba, al ejecutar. 3. Al acabar la vida de su dueño. 4. Cuadrática. Si has fallado dos o más, pasa por el [repaso de entrada](../inicio/README.md).

## Qué sabrás al salir

Repartir el trabajo de un programa entre varios hilos, demostrar que el resultado no cambia, medir lo que ganas y cerrarlo sin perder nada. Lo demostrarás con un índice de palabras que recorre una carpeta entera.

## Índice

### Hacer varias cosas

- [1. Hilos](01.md) · ¿Qué gano al hacer dos cosas a la vez?
- [2. `Send` y `Sync`](02.md) · ¿Cómo impide Rust una carrera de datos?
- [3. Canales](03.md) · ¿Y si en vez de compartir, envío?

### Compartir

- [4. Estado compartido](04.md) · ¿Quién tiene la llave?
- [5. Coordinar hilos](05.md) · ¿Cómo espero sin gastar procesador?
- [6. Interbloqueos y carreras lógicas](06.md) · ¿Por qué se congela sin dar ningún error?
- [7. Atómicos, primer contacto](07.md) · ¿Puedo contar sin cerrojo?

### Repartir y confiar

- [8. Paralelismo de datos](08.md) · ¿Cuándo no compensa paralelizar?
- [9. Grupo de hilos y cierre ordenado](09.md) · ¿Cómo apago sin perder trabajo?
- [10. Probar código concurrente](10.md) · ¿Cómo repito un fallo que aparece a veces?

### Demostrarlo

- [11. Proyecto · Procesador paralelo de archivos](11.md) · ¿Obtengo el mismo resultado, más rápido?
- [12. Evaluación del nivel](12.md)

## Preparar el taller

```powershell
Set-Location X:\rust\etapa-3\nivel-8
$destino = Join-Path $HOME ("rust-nivel-8-" + [guid]::NewGuid().ToString())
New-Item -ItemType Directory -Path $destino
Copy-Item -Path Cargo.toml,Cargo.lock,.gitignore,src,examples,tests -Destination $destino -Recurse
Set-Location -LiteralPath $destino
New-Item -ItemType File -Path examples\prueba.rs
code .
```

Si el libro está en otra carpeta, cambia la primera línea. Los programas cortos van en `examples\prueba.rs` y se ejecutan con `cargo run --quiet --example prueba`. Para **medir tiempos**, añade siempre `--release`.

```powershell
cargo test
cargo run --quiet --release -- X:\rust --buscar hilo --medir
```

## Cómo estudiar este nivel

* **Ejecuta cada programa cinco veces**, no una. Fíjate en lo que cambia y pregúntate si debería.
* **Dibuja columnas**, una por hilo, con el tiempo hacia abajo. Casi todos los errores se ven en ese papel.
* **Ten a mano Ctrl+C.** Vas a colgar programas a propósito.
* **Los capítulos 4, 5, 6 y 9** piden dos sesiones. El 7 se puede leer una vez y volver a él después del 10.

## ¿Qué herramienta uso?

| Quiero… | Herramienta | Capítulo |
|---|---|---|
| La misma operación sobre muchos datos | `rayon` | [8](08.md) |
| Unas pocas tareas dentro de una función | `thread::scope` | [1](01.md) |
| Pasar datos de un hilo a otro | `sync_channel` | [3](03.md) |
| Varios hilos modificando lo mismo | `Mutex`, con `Arc` si hace falta | [4](04.md) |
| Un contador o una señal | Atómico | [7](07.md) |
| Preparar algo una vez | `LazyLock`, `OnceLock` | [4](04.md) |
| Esperar a que se cumpla una condición | `Condvar` | [5](05.md) |
| Que cada uno tenga lo suyo y juntar | Nada: es lo mejor | [8](08.md), [11](11.md) |

## Errores que verás aquí

| Código o síntoma | Qué dice | Capítulo |
|---|---|---|
| E0277, «cannot be sent between threads» | El tipo no es `Send` | [2](02.md) |
| E0277, «cannot be shared between threads» | El tipo no es `Sync` | [2](02.md) |
| E0373 | El cierre presta algo que puede desaparecer | [1](01.md) |
| E0382 | Usas algo que ya enviaste | [3](03.md) |
| E0594, E0596 | Modificas a través de algo compartido | [4](04.md), [8](08.md) |
| `PoisonError` | Un hilo falló con el cerrojo cogido | [4](04.md) |
| No termina, procesador a cero | Interbloqueo, o un canal sin cerrar | [3](03.md), [6](06.md) |
| No termina, procesador al máximo | Espera activa | [5](05.md) |

## Glosario del nivel

| Término | En pocas palabras | Capítulo |
|---|---|---|
| Atómico | Que ocurre en un solo paso para los demás | [7](07.md) |
| Barrera | Punto donde se espera a todos | [5](05.md) |
| Carrera de datos | Dos acceden a lo mismo, uno escribe y nadie coordina | [2](02.md) |
| Carrera lógica | Lo que comprobaste ya no es verdad cuando actúas | [6](06.md) |
| Cerrojo | Lo que garantiza que entre uno solo | [4](04.md) |
| Concurrencia | Llevar varias cosas a medias | [1](01.md) |
| Contrapresión | El lento frena al rápido | [3](03.md) |
| Envenenado | Cerrojo cuyo último usuario falló | [4](04.md) |
| Espera activa | Preguntar sin parar | [5](05.md) |
| Grupo de hilos | Trabajadores fijos que se reutilizan | [9](09.md) |
| Guarda | Llave que se devuelve sola | [4](04.md) |
| Hilo | Línea de ejecución dentro de un programa | [1](01.md) |
| Interbloqueo | Esperas que forman un círculo | [6](06.md) |
| Paralelismo | Hacer varias cosas en el mismo instante | [1](01.md) |
| Sección crítica | Lo que se hace con el cerrojo cogido | [6](06.md) |

---

[Repaso de entrada](../inicio/README.md) · [Etapa 3](../README.md) · [Empezar el capítulo 1](01.md)
