# Itinerario F · Videojuegos y gráficos

[Libro](../../../README.md) · [Etapa 5](../../README.md) · [Todos los itinerarios](../README.md) · [Empezar el capítulo F1](01.md)

Un juego es un programa que miente sesenta veces por segundo. Dibuja una imagen quieta, la cambia un poco y dibuja otra, y tu cerebro pone el movimiento. Entre una mentira y la siguiente hay 16 milisegundos para leer los mandos, mover el mundo, decidir qué hacen los enemigos y pintarlo todo.

En este itinerario construirás primero las piezas a mano: el bucle, un motor de entidades, las colisiones y un efecto gráfico. Después usarás **Bevy**, el motor más conocido de Rust, y sabrás qué hay debajo. Al final habrá un juego completo, con menú, récord y pruebas que lo juegan solas.

## Qué necesitas saber al entrar

1. ¿Qué es un trait y qué gana una función al ser genérica?
2. ¿Por qué no puedes cambiar un `Vec` mientras lo recorres?
3. ¿Qué hace `RefCell`?
4. ¿Qué son el seno y el coseno, aunque sea por encima?

**Respuestas.** 1. Una lista de capacidades; la función acepta cualquier tipo que las tenga. 2. Porque el recorrido tiene un préstamo, y cambiar exige otro exclusivo. 3. Comprueba los préstamos al ejecutar en lugar de al compilar. 4. Si caminas por un círculo de radio 1, el coseno dice cuánto estás a la derecha y el seno cuánto estás arriba.

No hace falta saber dibujar. Todo está hecho con rectángulos, círculos y colores.

## Índice

- [F1. Bucle de juego](01.md) · ¿Qué pasa en cada fotograma?
- [F2. Entidades y sistemas](02.md) · ¿Cómo organizo mil objetos?
- [F3. Matemáticas y física](03.md) · ¿Por qué atraviesa la pared?
- [F4. Dibujar con la GPU](04.md) · ¿Cómo aparece un triángulo?
- [F5. Proyecto · Un juego completo](05.md) · ¿Puedo defender mis decisiones?

## Preparar el taller

```powershell
Set-Location X:\rust\etapa-5\nivel-15\f-videojuegos
$destino = Join-Path $HOME ("rust-15f-" + [guid]::NewGuid().ToString())
New-Item -ItemType Directory -Path $destino
Copy-Item -Path motor,efecto,juego -Destination $destino -Recurse
Set-Location -LiteralPath (Join-Path $destino "motor")
cargo run --quiet --example pelota
```

| Carpeta | Qué es | Capítulos | Dependencias |
|---|---|---|---|
| `motor` | Las piezas hechas a mano | F1, F2 y F3 | Ninguna |
| `efecto` | Una ciudad junto al agua, dibujada con la GPU | F4 | `wgpu` |
| `juego` | *Hora de merendar*, el juego completo | F2 y F5 | `bevy` |

**Avisa a tu ordenador.** Bevy son cientos de paquetes. La primera compilación tarda varios minutos, y la carpeta `target` ocupa varios gigas. Las siguientes son mucho más cortas. Lánzala antes de ir a por un café:

```powershell
Set-Location ..\juego
cargo build --tests --bins --examples
```

> Los programas se han ejecutado en Linux: el motor y las pruebas, tal cual; los gráficos, con una tarjeta emulada por programa. En Windows usan DirectX o Vulkan a través de las mismas bibliotecas, pero ahí no lo hemos probado.

## Glosario del itinerario

| Término | En pocas palabras | Capítulo |
|---|---|---|
| Fotograma | Una de las imágenes que forman el movimiento | [F1](01.md) |
| Paso fijo | Simular siempre el mismo trocito de tiempo | [F1](01.md) |
| Interpolar | Dibujar un punto intermedio entre dos pasos | [F1](01.md) |
| ECS | Entidades, componentes y sistemas | [F2](02.md) |
| Consulta | «Dame todo lo que tenga esto y esto otro» | [F2](02.md) |
| Vector | Una flecha: cuánto en horizontal y cuánto en vertical | [F3](03.md) |
| Transformación | Posición, giro y escala | [F3](03.md) |
| AABB | Un rectángulo sin girar, la forma más barata para chocar | [F3](03.md) |
| GPU | Un procesador con miles de ayudantes que hacen lo mismo a la vez | [F4](04.md) |
| Sombreador | El programa que ejecuta cada ayudante | [F4](04.md) |
| Tubería | La configuración completa de un dibujo | [F4](04.md) |

## Para seguir

* *Game Programming Patterns*, de Robert Nystrom, gratuito en la web. Un clásico.
* Los ejemplos de Bevy, cientos de programas cortos, uno por idea. Fíjate en que sean de **tu** versión: Bevy cambia bastante de una a otra.
* *Learn Wgpu*, para dibujar en una ventana paso a paso.
* *Fix Your Timestep!*, de Glenn Fiedler, el artículo del que sale el capítulo F1.
* Otros motores en Rust: Fyrox, con editor, y macroquad, el más sencillo para empezar.

---

[Todos los itinerarios](../README.md) · [Empezar el capítulo F1](01.md)
