# Nivel 12 · Programación de sistemas

> **Pregunta del nivel:** ¿qué ocurre entre mi programa y la máquina?

Hasta aquí has pedido cosas a `std` y han ocurrido. En este nivel levantas la tapa: cómo se convierte el texto en instrucciones, quién abre los archivos, qué es de verdad una dirección de memoria y cómo se habla con código escrito en C.

No hace falta querer escribir un sistema operativo. Estos temas explican los errores más desconcertantes del trabajo diario: un programa que se cuelga al lanzar otro, un archivo vacío tras un apagón, un «unresolved external symbol» o un cierre sin mensaje.

## Qué necesitas saber al entrar

1. ¿Qué diferencia hay entre un `String` y un `&str` en memoria?
2. ¿Qué hace `?` con un `io::Error`?
3. ¿Qué promete quien escribe un bloque `unsafe`?
4. ¿Qué garantiza `Drop` y cuándo se ejecuta?

**Respuestas.** 1. El primero es dueño de su memoria. El segundo es una dirección y una longitud prestadas. 2. Lo devuelve desde la función, convertido si hace falta. 3. Que se cumplen las condiciones que el compilador no puede comprobar. 4. Que se ejecuta al salir de ámbito, también con un pánico, pero no con `process::exit` ni si se corta la luz.

Si la tercera te ha hecho dudar, repasa los capítulos 6 y 7 del nivel 11. Aquí hay `unsafe` en los capítulos 3, 5 y 9.

## Qué sabrás al salir

* Seguir una función desde el texto hasta las instrucciones.
* Lanzar y conectar procesos sin atascos.
* Guardar datos que sobreviven a un corte, y demostrarlo.
* Envolver una biblioteca de C en una interfaz segura.
* Escribir código que funciona sin sistema operativo.
* Investigar una caída sin mensaje.

## Índice

**La máquina**

1. [Del código fuente a la máquina](01.md)
2. [Procesos y llamadas al sistema](02.md)
3. [Memoria virtual](03.md)
4. [Archivos que sobreviven a un corte](04.md)

**La frontera**

5. [Hablar con C](05.md)
6. [Scripts de construcción](06.md)
7. [Entrada y salida multiplexada](07.md)
8. [Rust sin biblioteca estándar](08.md)

**El fondo**

9. [Leer y escribir ensamblador](09.md)
10. [Depurar a bajo nivel](10.md)

**Integrar**

11. [Proyecto: un intérprete de órdenes](11.md)
12. [Evaluación del nivel 12](12.md)

Los capítulos 1 a 4 conviene leerlos en orden. Después, el 6 necesita el 5 y el 11 necesita el 2. Los demás se pueden saltar y volver.

## Preparar el taller

```powershell
New-Item -ItemType Directory -Force "$HOME\practicas" | Out-Null
Copy-Item -Recurse .\etapa-4\nivel-12 "$HOME\practicas\nivel-12"
Set-Location "$HOME\practicas\nivel-12"
cargo test --workspace
```

Necesitas Rust 1.101 o posterior. El paquete `medidas` compila un archivo en C con las herramientas de Visual Studio que ya instalaste con Rust.

| Paquete | Capítulo | Qué es |
|---|---|---|
| `taller` | 1 a 10 | Los experimentos |
| `medidas` | 6 | Una biblioteca en C con su envoltorio |
| `fijo` | 8 | Textos sin memoria dinámica ni sistema |
| `concha` | 11 | El intérprete de órdenes |

Para algunos capítulos hacen falta extras, que se instalan cuando toquen:

```powershell
rustup target add x86_64-unknown-linux-gnu thumbv7em-none-eabi
rustup toolchain install nightly --component miri,rust-src
```

## Cómo estudiar este nivel

* **Provoca los atascos.** Un programa colgado enseña más que diez párrafos sobre tuberías. Se sale con Ctrl+C.
* **Mira tu sistema mientras tanto.** Ten abierto el Administrador de tareas, o *Process Explorer* de Microsoft, que muestra los archivos abiertos de cada proceso.
* **Trabaja en una copia.** Varios experimentos fallan a propósito.
* **No memorices tablas.** Vuelve a ellas. Lo que importa es saber que la pregunta existe.

## ¿Está guardado?

| Después de… | Falla el programa | Se va la luz |
|---|---|---|
| Escribir en un `BufWriter` | Perdido | Perdido |
| `flush()` | A salvo | Quizá perdido |
| `sync_data()` o `sync_all()` | A salvo | A salvo |

## Reglas para no atascarse con procesos

1. Lee antes de esperar.
2. Suelta el extremo de escritura cuando acabes.
3. Mueve los extremos, no los copies.
4. Cada `spawn` tiene su `wait`.
5. Los argumentos se pasan separados.

## Preguntas a una función de C

¿Quién libera? ¿Cuánto vive? ¿Puede ser nulo? ¿Cómo avisa de un error? ¿Se puede usar desde varios hilos?

## Errores que verás aquí

| Mensaje | Capítulo |
|---|---|
| «unresolved external symbol», «undefined reference» | 1, 5 y 6 |
| E0463, «can't find crate for `std`» | 8 |
| `0xC0000005`, *segmentation fault* | 3 y 10 |
| «has overflowed its stack» | 3 |
| `dangling_pointers_from_temporaries` | 5 |
| «failed to run custom build command» | 6 |
| `WouldBlock`, `BrokenPipe` | 2 y 7 |

## Glosario

| Término | Significado |
|---|---|
| **ABI** | Las reglas para llamarse entre funciones ya compiladas |
| **Descriptor, handle** | El número con el que el sistema nombra algo que tienes abierto |
| **Enlazador** | Programa que une los objetos y las bibliotecas |
| **Fallo de página** | Aviso del procesador de que una dirección no tiene memoria detrás |
| **Llamada al sistema** | Petición de un programa al núcleo |
| **MIR** | Forma intermedia en la que Rust comprueba los préstamos |
| **Núcleo** | La parte del sistema con permiso para todo |
| **Página** | Bloque de memoria, normalmente de 4 KB, que se traduce entero |
| **Registro** | Hueco de memoria dentro del procesador |
| **Símbolo** | Nombre de una función o variable en un archivo objeto |
| **Tubería** | Depósito pequeño del núcleo que une dos procesos |
| **Volcado** | Copia de la memoria de un proceso en el momento de caer |

---

[Nivel 11](../nivel-11/README.md) · [Etapa 4](../README.md) · [Nivel 13](../nivel-13/README.md)
