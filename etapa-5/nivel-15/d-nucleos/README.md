# Itinerario D · Núcleos y Linux

[Libro](../../../README.md) · [Etapa 5](../../README.md) · [Todos los itinerarios](../README.md) · [Empezar el capítulo D1](01.md)

Tus programas siempre han tenido una red debajo. Pedías memoria y aparecía. Escribías en pantalla y salía. Si te equivocabas, alguien paraba tu programa y el resto del ordenador seguía. Ese alguien es el **núcleo** del sistema operativo.

En este itinerario serás tú ese alguien. Empezarás con una máquina que solo sabe ejecutar instrucciones y acabarás con un núcleo que reparte memoria y procesador entre programas que no se fían unos de otros. Por el camino escribirás también dentro del núcleo más usado del mundo, Linux.

**No hay peligro para tu ordenador.** Todo se ejecuta en máquinas emuladas por QEMU. Si el núcleo se estropea, se cierra una ventana.

## Qué necesitas saber al entrar

1. ¿Qué es un puntero crudo y qué promete quien escribe `unsafe`?
2. ¿Qué queda disponible con `#![no_std]`?
3. ¿Qué hace `Drop` y en qué momento?
4. ¿Qué diferencia hay entre la pila y el montículo?

**Respuestas.** 1. Una dirección sin garantías: quien escribe `unsafe` promete que es válida y que nadie más la está cambiando. 2. `core`, y también `alloc` si alguien pone un asignador. Ni archivos, ni hilos, ni `println!`. 3. Libera lo que un valor posee, cuando su dueño sale de escena. 4. La pila crece y mengua con las funciones. El montículo guarda cosas que viven lo que haga falta.

No necesitas saber ensamblador. Aparecen unas pocas instrucciones, y todas se explican.

## Por qué RISC-V

Tu ordenador lleva seguramente un procesador x86-64 o ARM. El núcleo del libro es para **RISC-V**, y hay razones:

* **Se arranca en una página.** Un x86 despierta fingiendo ser un ordenador de 1978 y hay que ir cambiándolo de modo. RISC-V empieza ya en 64 bits.
* **Rust estable.** Las interrupciones de x86 necesitan una función especial del compilador que todavía exige `nightly`. Aquí basta el Rust que ya tienes.
* **Las ideas son las mismas.** Privilegios, trampas, tablas de páginas y cambio de contexto existen en los tres. Cambian los nombres.

QEMU imita el procesador entero, así que da igual cuál tengas.

## Índice

- [D1. Arranque y pantalla](01.md) · ¿Quién ejecuta la primera instrucción?
- [D2. Excepciones y memoria](02.md) · ¿Qué ocurre cuando el núcleo falla?
- [D3. Procesos y planificación](03.md) · ¿Quién reparte la CPU?
- [D4. Rust en Linux](04.md) · ¿Cómo entro en un núcleo existente?
- [D5. Proyecto · Núcleo mínimo](05.md) · ¿Puedo defender mis decisiones?

## Preparar el taller

```powershell
winget install --id SoftwareFreedomConservancy.QEMU
rustup target add riscv64imac-unknown-none-elf
$env:Path += ";C:\Program Files\qemu"
qemu-system-riscv64 --version
```

Si la última orden no se reconoce, busca dónde se instaló QEMU y corrige la tercera línea. Esa línea vale solo para la terminal abierta.

```powershell
Set-Location X:\rust\etapa-5\nivel-15\d-nucleos
$destino = Join-Path $HOME ("rust-15d-" + [guid]::NewGuid().ToString())
New-Item -ItemType Directory -Path $destino
Copy-Item -Path nucleo,modulo,vigia -Destination $destino -Recurse
Set-Location -LiteralPath (Join-Path $destino "nucleo")
cargo run --quiet --release --example minimo
```

Tiene que aparecer `Hola desde el metal`. Para salir de QEMU en cualquier momento: **Ctrl+A**, suelta, y luego **X**.

| Carpeta | Qué es | Capítulos |
|---|---|---|
| `nucleo` | El núcleo propio, con sus ejemplos y pruebas | D1, D2, D3 y D5 |
| `modulo` | Un módulo para el núcleo de Linux | D4 |
| `vigia` | Un programa que se ejecuta dentro de Linux con eBPF | D4 |

El capítulo D4 necesita Linux. En Windows sirve WSL2, y el capítulo cuenta hasta dónde llega. Los demás funcionan directamente en PowerShell.

## Glosario del itinerario

| Término | En pocas palabras | Capítulo |
|---|---|---|
| Núcleo | El programa que manda en la máquina y reparte lo que hay | [D1](01.md) |
| Guion de enlace | Archivo que dice en qué dirección va cada parte | [D1](01.md) |
| Trampa | Salto obligado al núcleo por un fallo, un aviso o una petición | [D2](02.md) |
| Marco de trampa | Todos los registros, guardados para poder volver | [D2](02.md) |
| Página | Trozo de 4096 bytes, la unidad con la que se reparte la memoria | [D2](02.md) |
| Tabla de páginas | El plano que convierte direcciones virtuales en físicas | [D2](02.md) |
| Asignador | Quien decide qué bytes entrega `Box::new` | [D2](02.md) |
| Cambio de contexto | Dejar una tarea a medias y seguir con otra | [D3](03.md) |
| Planificador | Quien decide a quién le toca | [D3](03.md) |
| Llamada al sistema | La única puerta de un programa hacia el núcleo | [D3](03.md) |
| Módulo | Trozo de núcleo que se carga con la máquina en marcha | [D4](04.md) |
| eBPF | Programas pequeños y revisados que se ejecutan dentro de Linux | [D4](04.md) |

## Para seguir

* *Writing an OS in Rust*, de Philipp Oppermann. El mismo viaje, en x86-64.
* *xv6*, el núcleo de clase del MIT, en C y para RISC-V. Se lee entero en unas semanas.
* La carpeta `rust` y `samples/rust` del código de Linux, y la web `rust-for-linux.com`.
* *Learning eBPF*, de Liz Rice, y la documentación de Aya.

---

[Todos los itinerarios](../README.md) · [Empezar el capítulo D1](01.md)
