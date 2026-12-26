# Itinerario B · Sistemas embebidos

[Libro](../../../README.md) · [Etapa 5](../../README.md) · [Todos los itinerarios](../README.md) · [Empezar el capítulo B1](01.md)

Una lavadora, un ascensor, un marcapasos. Dentro hay un ordenador minúsculo sin pantalla, sin disco y **sin sistema operativo**. Solo está tu programa, y si se equivoca no hay nadie por encima que lo arregle.

En este itinerario controlarás un microcontrolador: encenderás una luz escribiendo en una dirección de memoria, hablarás con un termómetro por dos cables, atenderás interrupciones y acabarás con una estación de sensores que casi siempre está dormida.

**No necesitas comprar nada.** Usaremos una placa emulada por QEMU, un programa gratuito. Cada capítulo explica qué cambiaría en una placa de verdad.

## Qué necesitas saber al entrar

1. ¿Qué es un puntero crudo y por qué leerlo necesita `unsafe`?
2. ¿Qué significa `#![no_std]`?
3. ¿Para qué sirve `PhantomData`?
4. ¿Qué diferencia hay entre `Ordering::Relaxed` y `Ordering::Release`?

**Respuestas.** 1. Una dirección sin garantías: quien escribe el código promete que es válida. 2. Que el programa no usa la biblioteca estándar, solo `core`, porque no hay sistema operativo debajo. 3. Para que un tipo recuerde algo que no guarda. 4. `Release` publica además lo escrito antes. `Relaxed` solo garantiza la operación en sí.

## Índice

- [B1. El microcontrolador](01.md) · ¿Cómo enciende el código una luz?
- [B2. Periféricos y HAL](02.md) · ¿Cómo reutilizo un controlador?
- [B3. Interrupciones y tiempo](03.md) · ¿Qué no puede esperar?
- [B4. Async con Embassy](04.md) · ¿Cómo duermo sin perder eventos?
- [B5. Proyecto · Estación de sensores](05.md) · ¿Puedo defender mis decisiones?

## Preparar el taller

Instala el emulador y el compilador para el procesador de la placa. La primera orden pide permiso de administrador:

```powershell
winget install --id SoftwareFreedomConservancy.QEMU
rustup target add thumbv7m-none-eabi
$env:Path += ";C:\Program Files\qemu"
qemu-system-arm --version
```

Si la última orden no se reconoce, busca dónde se instaló QEMU y corrige la tercera línea. Esa línea vale solo para la terminal abierta. Para dejarlo fijo, añade la carpeta en «Editar las variables de entorno del sistema».

```powershell
Set-Location X:\rust\etapa-5\nivel-15\b-embebidos
$destino = Join-Path $HOME ("rust-15b-" + [guid]::NewGuid().ToString())
New-Item -ItemType Directory -Path $destino
Copy-Item -Path placa,sensor -Destination $destino -Recurse
Set-Location -LiteralPath (Join-Path $destino "placa")
cargo run --quiet --release --example parpadeo
```

Hay **dos** paquetes, y la separación importa:

| Paquete | Se ejecuta en | Contiene |
|---|---|---|
| `sensor` | Cualquier sitio, también tu ordenador | El controlador del termómetro y las decisiones |
| `placa` | El microcontrolador | Los registros, los pines, el reloj y los programas |

### Manejar la placa emulada

| Tecla | Qué hace |
|---|---|
| Ctrl+A y luego X | Apaga la placa |
| Ctrl+A y luego C | Entra en el monitor de QEMU, y vuelve |

Desde el monitor puedes calentar el termómetro, en milésimas de grado:

```text
qom-set /machine/peripheral/termometro temperature 28500
```

Al arrancar, el termómetro marca 0 °C hasta que lo cambies. Los resultados del libro se tomaron con temperaturas distintas, que se indican en cada caso. QEMU puede mostrar avisos propios, como «Timer with period zero, disabling». No son de tu programa.

## Si tienes una placa de verdad

Una buena opción para empezar es la micro:bit v2: cuesta poco, tiene luces, botones y termómetro, y lleva dentro el aparato que permite programarla por USB. Otras populares son la Raspberry Pi Pico 2 y las Nucleo de ST.

| Cosa | En el libro | En una placa real |
|---|---|---|
| Destino del compilador | `thumbv7m-none-eabi` | El de su procesador. La micro:bit v2 usa `thumbv7em-none-eabihf` |
| Mapa de memoria | `memory.x` de este proyecto | El de su microcontrolador |
| `runner` en `.cargo/config.toml` | QEMU | `probe-rs run --chip` y el nombre del chip |
| Registros y pines | Escritos a mano | Una biblioteca como `embassy-nrf`, `embassy-rp` o `embassy-stm32` |
| `sensor` | Igual | **Igual, sin cambiar una línea** |

Los programas del libro se han ejecutado en la placa emulada y no en una física. Antes de conectar nada a una real, comprueba el voltaje que admite.

## Glosario del itinerario

| Término | En pocas palabras | Capítulo |
|---|---|---|
| Microcontrolador | Procesador, memoria y periféricos en un solo chip | [B1](01.md) |
| Registro de periférico | Dirección de memoria que en realidad es un mando | [B1](01.md) |
| Volátil | Lectura o escritura que el compilador no puede quitar ni juntar | [B1](01.md) |
| Hoja de datos | Documento que dice qué hace cada dirección | [B1](01.md) |
| HAL | Capa que da nombres y tipos a los registros | [B2](02.md) |
| GPIO | Patas que se ponen a uno o a cero | [B2](02.md) |
| I2C, SPI | Formas de hablar con otros chips por pocos cables | [B2](02.md) |
| Interrupción | Un aviso del hardware que para lo que estabas haciendo | [B3](03.md) |
| Sección crítica | Trozo en el que no se admiten interrupciones | [B3](03.md) |
| Latencia | Tiempo entre el aviso y su atención | [B3](03.md) |
| DMA | Ayudante que copia datos sin molestar al procesador | [B3](03.md) |
| Ejecutor | Quien decide qué tarea avanza | [B4](04.md) |
| Histéresis | Margen para que una alarma no tiemble | [B5](05.md) |

## Para seguir

* *The Embedded Rust Book* y *Discovery*, los dos libros oficiales del grupo de trabajo de Rust embebido.
* La documentación de Embassy, con ejemplos para decenas de placas.
* La hoja de datos de **tu** chip. Son cientos de páginas y se lee como un diccionario.

---

[Todos los itinerarios](../README.md) · [Empezar el capítulo B1](01.md)
