# Nivel 13 · Rendimiento

> **Pregunta del nivel:** ¿por qué es lento, y cómo demuestro que ya no lo es?

Rust es rápido, y un programa en Rust puede ser lento perfectamente. En este nivel aprendes un método: medir, encontrar el punto caliente, cambiar una cosa y volver a medir. Y aprendes cómo funciona la máquina lo justo para que tus hipótesis sean buenas.

Verás resultados que contradicen consejos muy repetidos. Todos los números salen de los programas que tienes en el taller, así que puedes comprobarlos, y discutirlos.

## Qué necesitas saber al entrar

1. ¿Qué hace `--release`?
2. ¿Qué diferencia hay entre `iter()` e `into_iter()`?
3. ¿Cuándo pide memoria un `String`?
4. ¿Qué permite `thread::scope` que no permite `thread::spawn`?

**Respuestas.** 1. Compila optimizando, sin comprobar desbordamientos. 2. El primero presta los elementos y el segundo los entrega. 3. Al crearse con contenido y al quedarse sin capacidad. 4. Que los hilos tomen prestadas variables locales.

No hace falta haber hecho el nivel 12. El capítulo 6 usa `unsafe`, que se explica en el nivel 11.

## Qué sabrás al salir

* Medir una función y saber si la diferencia es real.
* Encontrar qué parte de un programa gasta el tiempo.
* Colocar los datos para que la memoria no sea un freno.
* Quitar reservas de memoria, y protegerlo con pruebas.
* Repartir trabajo entre núcleos sin que se estorben.
* Hablar de latencia con percentiles.

## Índice

**El método**

1. [Medir sin engañarse](01.md)
2. [Encontrar el punto caliente](02.md)

**La memoria**

3. [Caché y disposición de datos](03.md)
4. [Reservar menos memoria](04.md)

**El cálculo**

5. [Ayudar al compilador](05.md)
6. [Vectorización y SIMD](06.md)
7. [Escalar con núcleos](07.md)

**El conjunto**

8. [Latencia y carga](08.md)
9. [Tamaño y tiempo de compilación](09.md)

**Integrar**

10. [Proyecto: un analizador optimizado](10.md)
11. [Evaluación del nivel 13](11.md)

Empieza por los dos primeros, siempre. Los capítulos 3 a 9 se pueden leer en el orden que te pida tu problema.

## Preparar el taller

```powershell
New-Item -ItemType Directory -Force "$HOME\practicas" | Out-Null
Copy-Item -Recurse .\etapa-4\nivel-13 "$HOME\practicas\nivel-13"
Set-Location "$HOME\practicas\nivel-13"
cargo test --workspace
cargo run --release --quiet -p taller --example cola
```

Necesitas Rust 1.101 o posterior.

| Paquete | Capítulo | Qué es |
|---|---|---|
| `taller` | 1 a 8 | Los experimentos, en `examples` y `benches` |
| `registros` | 10 | El analizador, en cuatro versiones |

## Cómo estudiar este nivel

* **Escribe tu predicción antes de medir.** Con un número. Si no, luego siempre «ya lo sabías».
* **`--release`, siempre.**
* **Cierra programas** antes de las mediciones que te importen.
* **Tus tiempos serán distintos** de los del libro. Si las proporciones también lo son, has encontrado algo interesante.
* **Guarda lo que no funcionó.** Un cuaderno con «probé esto y no mejoró» ahorra repetirlo.

## El orden en que se gana

| Paso | Ganancia habitual |
|---|---|
| No hacer el trabajo | Todo |
| Otro algoritmo o estructura | 10 a 1000 veces |
| Menos copias y mejor colocadas | 2 a 20 veces |
| Más núcleos | Hasta los que tengas |
| SIMD en un bucle concreto | 2 a 10 veces |
| Ajustes de compilación | 0 a 20 % |

## Números para calcular de cabeza

| Operación | Tarda, más o menos |
|---|---|
| Una suma | 0,3 ns |
| Leer de la caché L1 | 1 ns |
| Fallar al adivinar un salto | 5 ns |
| Pedir y soltar memoria | 20 a 100 ns |
| Leer de la memoria principal | 100 ns |
| Llamada al sistema sencilla | 100 a 500 ns |
| Crear un hilo | 10 a 50 µs |
| Leer 4 KB de un disco SSD | 50 a 100 µs |
| Ida y vuelta en la misma ciudad | 1 a 5 ms |
| Ida y vuelta entre continentes | 100 a 200 ms |

Con esta tabla se descartan muchas ideas sin escribir código. Si cada petición hace una consulta de 5 ms, quitarle una reserva de memoria no se va a notar.

## Errores que verás aquí

| Mensaje o síntoma | Capítulo |
|---|---|
| 0,3 ns, o `inf` | 1 |
| «Unrecognized option» en `cargo bench` | 1 |
| Direcciones sin nombre en el perfil | 2 |
| `0xC000001D`, *illegal instruction* | 5 y 6 |
| E0133 con un intrínseco | 6 |
| Más hilos y más lento | 7 |

## Glosario

| Término | Significado |
|---|---|
| **AoS y SoA** | Lista de fichas y ficha de listas |
| **Arena** | Zona de memoria que se suelta entera de una vez |
| **Caudal** | Trabajo terminado por unidad de tiempo |
| **Falsa compartición** | Datos distintos en la misma línea de caché |
| **Inlining** | Copiar el cuerpo de una función donde se llama |
| **Intrínseco** | Función que equivale a una instrucción del procesador |
| **Latencia** | Lo que tarda una sola operación |
| **Línea de caché** | Bloque de 64 bytes que se mueve entero |
| **LTO** | Optimizar a través de los crates al enlazar |
| **Percentil** | Valor por debajo del cual está ese tanto por ciento |
| **PGO** | Compilar usando datos de una ejecución anterior |
| **Punto caliente** | La parte donde se va el tiempo |
| **SIMD** | Una instrucción sobre varios datos |

---

[Nivel 12](../nivel-12/README.md) · [Etapa 4](../README.md) · [Nivel 14](../nivel-14/README.md)
