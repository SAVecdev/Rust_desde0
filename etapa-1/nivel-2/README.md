# Nivel 2 · Fundamentos de programación en Rust

[Libro](../../README.md) · [Etapa 1](../README.md) · [Mapa editorial](../../MAPA.md) · [Empezar el capítulo 1](01.md)

Imagina que una persona intenta retirar más dinero del que tiene en un simulador. ¿Dónde se guarda el saldo? ¿Qué tipo representa sus céntimos? ¿Cómo se rechaza el retiro sin perder el saldo anterior? ¿Qué prueba demuestra que funcionó? Al terminar podrás contestar esas preguntas leyendo y modificando tu propio programa.

## Antes de empezar

Usaremos Windows y PowerShell. Una terminal es una ventana para escribir órdenes. Abre Inicio, busca PowerShell y pulsa Intro. Escribe una línea por vez, sin copiar el indicador que aparece a la izquierda. Si descargaste el libro en otra ubicación, sustituye la ruta por la carpeta que contiene el [manifiesto de este nivel](Cargo.toml).

```powershell
Set-Location X:\rust\etapa-1\nivel-2
rustc --version
cargo --version
cargo run --quiet --example turno
```

Rustc es el compilador que transforma el código en un programa. Cargo organiza la construcción. Este paquete utiliza la edición 2024 y necesita Rust estable 1.85 o superior con sus herramientas de enlace. Si alguna orden falla antes de llegar al ejemplo, consulta la [instalación y diagnóstico](../nivel-1/02.md). Todos los programas se construyen con la biblioteca estándar.

`cargo run` construye lo necesario y arranca el programa. `--quiet` reduce los avisos de Cargo. `--example turno` selecciona el archivo [examples/turno.rs](examples/turno.rs). Para los cuatro proyectos usamos `--bin` seguido del nombre. Ejecutar solo `cargo run` es ambiguo porque hay cuatro aplicaciones.

Si has llegado a la pantalla con «Inicio 12, libres 10, ocupadas 2», ya puedes hacer el primer experimento. Si mañana abres una terminal nueva, repite Set-Location para seguir trabajando en el paquete correcto.

### Preparar una copia para los fallos provocados

Los ejercicios piden cambiar líneas y observar errores. Crea una copia independiente en tu carpeta personal. El identificador nuevo permite repetir este paso sin reemplazar ejercicios previos. Desde la carpeta del nivel ejecuta el bloque siguiente.

```powershell
$destino = Join-Path $HOME ("rust-nivel-2-" + [guid]::NewGuid().ToString())
New-Item -ItemType Directory -Path $destino
Copy-Item -Path Cargo.toml,Cargo.lock,src,examples,tests -Destination $destino -Recurse
Set-Location -LiteralPath $destino
Get-Location
code .
```

Anota la ubicación que aparece. Si la orden code no está disponible, abre esa misma carpeta desde Archivo → Abrir carpeta en tu editor. Trabaja en la copia y lee los capítulos del original. Para volver a un ejemplo correcto, copia el bloque completo del capítulo en el archivo correspondiente, guarda y vuelve a ejecutar su orden. Cuando un bloque corto carece de `fn main()`, colócalo dentro de esa función salvo que defina otra función independiente.

### El archivo de pruebas

Muchos experimentos son programas cortos que se usan una vez. Para no crear un archivo por cada uno, reutiliza siempre el mismo. Créalo dentro de tu copia.

```powershell
New-Item -ItemType File -Path examples\prueba.rs
```

A partir de ahora, cuando un capítulo muestre un programa que no pertenece a un archivo concreto, pégalo en `examples\prueba.rs`, guarda y ejecuta:

```powershell
cargo run --quiet --example prueba
```

Los fragmentos sin `fn main()` van dentro de una. Escribe `fn main() {` encima y `}` debajo. Los que incluyen `#[test]` se comprueban con `cargo test --example prueba`.

Los mensajes de error aparecen como los verás tú, con la ruta `examples\prueba.rs`. Cuando el compilador añade listas muy largas, las cortamos con el signo `…`.

## Lo que ya traes de los niveles anteriores

Este programa resume lo que necesitas recordar. Si alguna línea te resulta extraña, vuelve al capítulo indicado antes de seguir.

```rust
fn doble(n: u32) -> u32 {
    n * 2
}

fn main() {
    // Un comentario explica una decisión al lector.
    let nombre = "Ana";
    println!("{nombre} tiene {} entradas", doble(3));
}
```

```text
Ana tiene 6 entradas
```

| Línea | Qué significa | Dónde se explica |
|---|---|---|
| `fn main()` | El punto por donde empieza el programa | [Empieza aquí](../inicio/README.md) |
| `let nombre = "Ana";` | Da un nombre a un valor | [Empieza aquí](../inicio/README.md) |
| `println!("{nombre}…")` | Muestra una línea. Las llaves se sustituyen por valores | [Nivel 1, capítulo 3](../nivel-1/03.md) |
| `fn doble(n: u32) -> u32` | Una función que recibe un entero y devuelve otro | [Nivel 1, capítulo 6](../nivel-1/06.md) |
| `n * 2`, sin punto y coma | El valor que entrega la función | [Nivel 1, capítulo 6](../nivel-1/06.md) |

Hay una plantilla más que usaremos mucho: `{:?}`. Muestra un dato con el formato de depuración, pensado para quien programa. Sirve para inspeccionar listas, parejas y resultados que `{}` no sabe mostrar.

### Prueba de entrada

1. ¿Qué ocurrirá si editas Ana por Luz sin guardar el archivo y ejecutas Cargo?
2. Si vendes tres de doce entradas, ¿qué dato conservarías para saber cuántas plazas tenía la sala inicialmente?
3. ¿Cómo sabrías si una venta se rechazó correctamente?

Comprueba tus respuestas. Cargo utiliza el archivo guardado. El aforo inicial debe seguir disponible aunque cambie la cantidad libre. Para verificar un rechazo observa tanto el mensaje como el saldo posterior. Estas tres ideas guiarán los talleres.

## Cómo está hecho cada capítulo

1. **Pregunta de partida y predicción.** Escribe tu respuesta antes de ejecutar.
2. **Experimento.** Un programa completo que puedes ejecutar tal cual.
3. **Por qué y para qué.** Qué problema resuelve cada idea y cuándo no conviene.
4. **Fallo provocado.** Lo rompes a propósito y lees el mensaje real.
5. **Tropiezos habituales.** Una tabla para cuando algo no salga.
6. **Repaso y taller.** Preguntas con respuesta y ejercicios con la solución plegada.

## Ruta de estudio

En cada sesión toma nota del primer punto donde tu predicción y la observación se separan. Ahí está lo que te falta por entender. Calcula una sesión por capítulo y dos por proyecto. No pases a los proyectos con dudas en los capítulos 7 y 8: son los que más se usan después.

### Datos y representación

- [1. Variables, mutabilidad y constantes](01.md) · ¿Qué conviene conservar cuando se vende una entrada?
- [2. Ámbitos, shadowing y bloques](02.md) · ¿Cómo puede un mismo nombre representar primero texto y después una longitud?
- [3. Enteros, límites y conversiones](03.md) · ¿Qué número llega a un contador de ocho bits cuando intentas guardar 300?
- [4. Decimales, booleanos, caracteres y texto](04.md) · ¿Por qué se ven dos temperaturas iguales y el programa dice que son diferentes?

### Operaciones y decisiones

- [5. Operadores, precedencia y cortocircuito](05.md) · ¿Cómo repartes 17 cuadernos en paquetes de cinco sin dividir por cero?
- [6. Tuplas, arrays, índices y porciones](06.md) · ¿Cómo guardas el nombre de un puesto y sus ventas de varios días?
- [7. Funciones, parámetros y valores de retorno](07.md) · ¿Cómo evitas repetir la misma cuenta cada vez que cambia el pedido?
- [8. Decisiones con if, else if y match](08.md) · ¿Qué regla gana si una solicitud incumple dos condiciones?

### Repetición y entrada

- [9. Recorridos con for, rangos y acumuladores](09.md) · ¿Cómo puedes obtener un total y una posición recorriendo las ventas una sola vez? Incluye el mostrador de la biblioteca del nivel 0
- [10. Repeticiones con while, loop, break y continue](10.md) · ¿Cómo detienes una búsqueda justo cuando sabes la respuesta?
- [11. Entrada, conversión y validación](11.md) · ¿Cómo distingues una línea vacía, un número imposible y una petición excesiva?
- [12. Recursividad y pila de llamadas](12.md) · ¿Qué queda pendiente cuando una función se llama a sí misma?

### Proyectos guiados

- [13. Proyecto 1 · Calculadora de dos operandos](13.md) · ¿Cómo informas de una operación inválida sin confundirla con un resultado cero?
- [14. Proyecto 2 · Conversor de temperaturas](14.md) · ¿En qué orden se aplican el cambio de escala y el desplazamiento?
- [15. Proyecto 3 · Adivina el número](15.md) · ¿Cómo puedes probar un juego si cada partida cambia de respuesta?
- [16. Proyecto 4 · Simulador de cajero](16.md) · ¿Cómo garantizas que una operación rechazada deje intacto el saldo?

### Cierre

- [17. Evaluación práctica y soluciones](17.md)

## Ejecutar los proyectos y verificar los resultados

```powershell
cargo run --bin calculadora
cargo run --bin conversor
cargo run --bin adivina -- 42
cargo run --bin cajero
```

Ejecuta cada línea por separado y responde a las preguntas antes de iniciar la siguiente. En el juego, omite `-- 42` para variar el secreto. En el cajero, escribe S para terminar. Tu progreso queda en los archivos que guardes. Los saldos y las partidas se reinician en cada ejecución.

```powershell
cargo test --offline
cargo fmt -- --check
cargo clippy --offline --all-targets -- -D warnings
```

La primera orden ejecuta las siete pruebas de los proyectos y cinco [pruebas de sesiones completas](tests/sesiones.rs). Cargo puede mostrar también grupos con cero pruebas. La segunda revisa el formato sin modificar los archivos. La tercera busca advertencias en todos los objetivos. Los componentes opcionales se instalan con `rustup component add rustfmt clippy` si faltan. Las pruebas de sesiones arrancan cada programa, le envían respuestas y comprueban lo que muestra. No hace falta que entiendas su código todavía, porque usa procesos y colecciones que se estudian más adelante.

## Glosario del nivel

| Término | En pocas palabras | Capítulo |
|---|---|---|
| Acumulador | Variable que resume lo que ya has recorrido | [9](09.md) |
| Ámbito | Zona donde un nombre existe | [2](02.md) |
| Arreglo o *array* | Cantidad fija de elementos del mismo tipo | [6](06.md) |
| Caso base | Situación que una recursión resuelve sin llamarse | [12](12.md) |
| Cortocircuito | No mirar la segunda condición si la primera ya decide | [5](05.md) |
| Desestructurar | Separar una tupla en sus piezas | [6](06.md) |
| Enlace | Asociación entre un nombre y un valor | [1](01.md) |
| Expresión | Código que produce un valor | [7](07.md) |
| Firma | Nombre, parámetros y resultado de una función | [7](07.md) |
| Guarda | Condición añadida a un patrón | [8](08.md) |
| Invariante | Lo que se cumple antes y después de cada operación | [16](16.md) |
| Mutabilidad | Permiso para cambiar un valor | [1](01.md) |
| *Panic* | Detención del programa ante una situación imposible de continuar | [3](03.md) |
| Porción o *slice* | Vista de una parte de los datos | [6](06.md) |
| Sentencia | Instrucción que hace algo y no entrega un valor | [7](07.md) |
| *Shadowing* | Un `let` que oculta a otro nombre igual | [2](02.md) |
| Tupla | Cantidad fija de datos que pueden ser distintos | [6](06.md) |
| Unidad, `()` | El valor que significa «nada que contar» | [2](02.md) |

## Chuleta

| Quiero… | Escribo |
|---|---|
| Un dato fijo | `const PRECIO: u32 = 275;` |
| Un dato que cambia | `let mut saldo = 0;` |
| Convertir sin perder datos | `u32::from(x)` o `u8::try_from(x)` |
| Sumar sabiendo si cabe | `a.checked_add(b)` |
| Mostrar dos decimales | `{:.2}` |
| Mostrar céntimos con dos cifras | `{}.{:02}` |
| Repetir del 1 al 10 | `for n in 1..=10` |
| Valor y posición | `for (i, v) in lista.iter().enumerate()` |
| Actuar solo si hay valor | `if let Some(x) = dato` |
| Elegir entre varios casos | `match dato { … }` |
| Convertir texto en número | `texto.trim().parse::<u32>()` |

---

[Etapa 1](../README.md) · [Empezar el capítulo 1](01.md) · [Continuar al nivel 3](../nivel-3/README.md)
