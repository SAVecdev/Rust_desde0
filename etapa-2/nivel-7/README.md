# Nivel 7 · Algoritmos y estructuras de datos

[Libro](../../README.md) · [Etapa 2](../README.md) · [Mapa editorial](../../MAPA.md) · [Empezar el capítulo 1](01.md)

Llevas niveles usando `HashMap`, `sort` y `BTreeMap` como cajas cerradas. Es hora de abrirlas. Vas a construir versiones pequeñas de casi todas, no para usarlas en tus programas, sino para saber **qué prometen, qué cuestan y cuándo fallan**.

Y hay algo más importante que las estructuras: aprenderás a **convencerte** de que un algoritmo es correcto, con invariantes, inducción y comparándolo con una solución tonta.

## Qué necesitas saber al entrar

1. ¿Qué colección usarías para saber si algo ya ha aparecido?
2. ¿Qué hace `take()` sobre un `Option`?
3. ¿Por qué `Option<Box<Nodo>>` compila y `Option<Nodo>` dentro de `Nodo` no?
4. ¿Qué comprueba una prueba de propiedades?

**Respuestas.** 1. `HashSet`. 2. Saca el valor y deja `None`. 3. Porque la caja tiene un tamaño fijo. 4. Que una frase se cumple para muchos datos inventados. Si has fallado dos o más, repasa los capítulos [7](../nivel-4/07.md) del nivel 4, [8](../nivel-5/08.md) y [9](../nivel-5/09.md) del nivel 5 y [8](../nivel-6/08.md) del nivel 6.

No hacen falta matemáticas avanzadas. Cuando aparezca un logaritmo, léelo como «cuántas veces puedo partir por la mitad».

## Qué sabrás al salir

Estimar el coste de un programa leyéndolo, elegir la estructura adecuada y justificar que el resultado es correcto. Lo demostrarás con un planificador de rutas que lee su mapa de un archivo.

## Índice

### Pensar

- [1. Cuánto cuesta un algoritmo](01.md) · ¿Qué pasa si hay mil veces más datos?
- [2. Búsqueda e invariantes](02.md) · ¿Por qué la búsqueda binaria es difícil de escribir?
- [3. Recursión e inducción](03.md) · ¿Cómo se resuelve algo usando lo mismo?
- [4. Ordenación](04.md) · ¿Qué orden pierdo al ordenar?

### Construir

- [5. Pilas, colas y listas enlazadas](05.md) · ¿Por qué las listas son un reto en Rust?
- [6. Tablas hash por dentro](06.md) · ¿Qué ocurre cuando dos claves chocan?
- [7. Árboles y montículos binarios](07.md) · ¿Cómo se mantiene el orden al insertar?
- [8. Índices en lugar de punteros](08.md) · ¿Cómo represento relaciones sin ciclos?

### Resolver

- [9. Grafos](09.md) · ¿Cuál es el camino más corto?
- [10. Técnicas de diseño](10.md) · ¿Pruebo todo o descarto antes?

### Demostrarlo

- [11. Proyecto · Planificador de rutas](11.md) · ¿Puedo demostrar que el resultado es correcto?
- [12. Evaluación del nivel](12.md)

## Preparar el taller

```powershell
Set-Location X:\rust\etapa-2\nivel-7
$destino = Join-Path $HOME ("rust-nivel-7-" + [guid]::NewGuid().ToString())
New-Item -ItemType Directory -Path $destino
Copy-Item -Path Cargo.toml,Cargo.lock,.gitignore,src,examples,tests,datos -Destination $destino -Recurse
Set-Location -LiteralPath $destino
New-Item -ItemType File -Path examples\prueba.rs
code .
```

Si el libro está en otra carpeta, cambia la primera línea. Los programas cortos van en `examples\prueba.rs` y se ejecutan con `cargo run --quiet --example prueba`. Cuando un fragmento use un tipo del experimento del capítulo, copia también su definición. Para **medir tiempos**, añade siempre `--release`.

```powershell
cargo test
cargo run --quiet -- datos/metro.txt Puerto Universidad
```

## Cómo estudiar este nivel

* **Papel y lápiz.** Dibuja el árbol, el montículo y la lista en cada paso. Es el nivel donde más ayuda.
* **Escribe el invariante antes que el bucle.** Al principio cuesta. En dos semanas te saldrá solo.
* **Ten siempre una versión tonta** con la que comparar.
* **No memorices algoritmos.** Recuerda la idea y las condiciones. El código se reconstruye.
* **Dos sesiones** para cada capítulo del 5 al 10. Es el nivel más denso de la etapa.

## Chuleta de costes

| Colección | Añadir | Buscar | Quitar | Especial |
|---|---|---|---|---|
| `Vec` | O(1)* al final | O(n) | O(n), o O(1) con `swap_remove` | `v[i]` O(1) |
| `Vec` ordenado | O(n) | O(log n) | O(n) | Rangos |
| `VecDeque` | O(1)* por los dos lados | O(n) | O(1) por los dos lados | |
| `HashMap` | O(1)* de media | O(1) de media | O(1) de media | Sin orden |
| `BTreeMap` | O(log n) | O(log n) | O(log n) | Rangos, primero, siguiente |
| `BinaryHeap` | O(1) de media | O(n) | O(log n) el mayor | Ver el mayor, O(1) |

El asterisco significa amortizado: alguna vez toca mudanza.

## Chuleta de técnicas

| Pista en el enunciado | Prueba con |
|---|---|
| «Está ordenado» o «a partir de cierto punto» | Búsqueda binaria |
| «Los k mayores», «el siguiente más urgente» | Montículo |
| «Menos pasos», «se puede llegar» | Anchura |
| «Menor coste» | Dijkstra |
| «Antes que», «depende de» | Orden topológico |
| «Encuentra una combinación que cumpla» | Vuelta atrás |
| «El mejor», y se repiten cálculos | Programación dinámica |

## Errores que verás aquí

| Código o mensaje | Qué dice | Capítulo |
|---|---|---|
| E0277 con `Ord` | Los decimales no tienen orden total | [4](04.md) |
| E0499 | Dos préstamos exclusivos del mismo `Vec` | [8](08.md) |
| E0507 | Sacas algo de detrás de un préstamo | [5](05.md) |
| «has overflowed its stack» | Demasiadas llamadas pendientes | [3](03.md) |
| «attempt to subtract with overflow» | Un índice por debajo de cero | [2](02.md) |

## Glosario del nivel

| Término | En pocas palabras | Capítulo |
|---|---|---|
| Amortizado | Caro a veces, barato en conjunto | [1](01.md) |
| Arena | Zona donde viven juntos todos los nodos | [8](08.md) |
| Arista | Unión entre dos nodos de un grafo | [9](09.md) |
| Caso base | El que se contesta sin preguntar | [3](03.md) |
| Cola de prioridad | Sale antes lo más importante | [7](07.md) |
| Estable | Los empatados conservan su orden | [4](04.md) |
| Generación | Número que invalida llaves viejas | [8](08.md) |
| Grafo | Puntos unidos por líneas | [9](09.md) |
| Inducción | Si vale el primero y cada uno arrastra al siguiente, valen todos | [3](03.md) |
| Invariante | Frase que el bucle nunca rompe | [2](02.md) |
| Montículo | Árbol donde cada padre supera a sus hijos | [7](07.md) |
| O grande | La forma en que crece el trabajo | [1](01.md) |
| Pila de llamadas | Memoria de las llamadas pendientes | [3](03.md) |
| Podar | Descartar una rama entera | [10](10.md) |
| Programación dinámica | Apuntar lo ya calculado | [10](10.md) |
| Voraz | Elegir lo mejor de ahora sin mirar atrás | [10](10.md) |

---

[Nivel anterior](../nivel-6/README.md) · [Etapa 2](../README.md) · [Empezar el capítulo 1](01.md)
