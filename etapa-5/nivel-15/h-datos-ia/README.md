# Itinerario H · Datos e inteligencia artificial

[Libro](../../../README.md) · [Etapa 5](../../README.md) · [Todos los itinerarios](../README.md) · [Empezar el capítulo H1](01.md)

Una ciudad tiene bicis de alquiler. Durante dos años se ha apuntado cada viaje: de dónde sale, a qué hora, si llovía. Son tres cuartos de millón de líneas aburridas. Y dentro está la respuesta a una pregunta que vale dinero: **¿cuántas bicis harán falta mañana a las ocho?**

En este itinerario irás de esas líneas a un servicio que contesta. Por el camino explorarás datos sin esperar, acelerarás Python con Rust, construirás el aprendizaje automático **desde cero** para ver que no hay magia, y servirás un modelo a otras personas midiendo lo que cuesta.

Los datos son inventados, y eso es una ventaja: conocemos la verdad que hay detrás, y podemos comprobar si el modelo la encuentra.

## Qué necesitas saber al entrar

1. ¿Qué diferencia hay entre `&[f64]` y `Vec<f64>`?
2. ¿Por qué un iterador no hace nada hasta que alguien lo consume?
3. ¿Qué es una media, y en qué se diferencia de la mediana?
4. Si una cuesta sube hacia la derecha, ¿hacia dónde caminas para bajar?

**Respuestas.** 1. El primero mira datos de otro, y el segundo los posee. 2. Porque es perezoso: solo describe el trabajo. 3. La media reparte el total a partes iguales. La mediana es el valor de en medio, y los casos exagerados no la mueven. 4. Hacia la izquierda. Con eso basta para entender cómo aprende una red de neuronas.

No hace falta recordar las derivadas del instituto. Se explican cuando aparecen, con cuestas.

## Índice

- [H1. Datos en columnas](01.md) · ¿Cómo exploro tantas filas sin esperar?
- [H2. Rust para Python](02.md) · ¿Cómo acelero solo la parte lenta?
- [H3. Aprender desde cero](03.md) · ¿Cómo aprende una red?
- [H4. Servir un modelo](04.md) · ¿Cómo uso un modelo en producción?
- [H5. Proyecto · Un servicio que predice](05.md) · ¿Puedo defender mis decisiones?

## Preparar el taller

```powershell
Set-Location X:\rust\etapa-5\nivel-15\h-datos-ia
$destino = Join-Path $HOME ("rust-15h-" + [guid]::NewGuid().ToString())
New-Item -ItemType Directory -Path $destino
Copy-Item -Path explora,veloz,aprende,inferencia,servicio -Destination $destino -Recurse
Set-Location -LiteralPath (Join-Path $destino "aprende")
cargo test
```

| Carpeta | Qué es | Capítulos | Dependencias |
|---|---|---|---|
| `explora` | Crea los datos y les hace preguntas | H1 y H5 | `polars` |
| `veloz` | Una extensión de Python escrita en Rust | H2 | `pyo3`, `numpy` y Python |
| `aprende` | Aprendizaje automático sin bibliotecas | H3 y H5 | Ninguna |
| `inferencia` | Reconoce cifras y las sirve por HTTP | H4 | `candle`, `tract`, `axum` |
| `servicio` | Predice cuántas bicis harán falta | H5 | Las de arriba |

**Polars y Candle son grandes.** La primera compilación de `explora`, `inferencia` y `servicio` tarda varios minutos cada una. Déjalas compilando mientras lees H1:

```powershell
Set-Location ..\explora
cargo build --examples
```

`servicio` usa las carpetas vecinas `explora` y `aprende`, así que cópialas juntas.

> Todo se ha ejecutado en Linux, sin tarjeta gráfica. Los tiempos que aparecen son de ese equipo. En el tuyo serán otros, y lo que importa es la proporción.

## Glosario del itinerario

| Término | En pocas palabras | Capítulo |
|---|---|---|
| Columnar | Guardar juntos los valores de una columna, no los de una fila | [H1](01.md) |
| Parquet | Un formato de archivo por columnas y comprimido | [H1](01.md) |
| Consulta perezosa | Describir todo primero, para que alguien lo ordene mejor | [H1](01.md) |
| Extensión | Una biblioteca nativa que se importa desde Python | [H2](02.md) |
| GIL | El turno de palabra de Python: habla un hilo cada vez | [H2](02.md) |
| Pérdida o error | Un número que dice cuánto se equivoca el modelo | [H3](03.md) |
| Gradiente | Hacia dónde crece el error, y cuánto | [H3](03.md) |
| Sobreajuste | Memorizar los ejemplos en lugar de entenderlos | [H3](03.md) |
| Inferencia | Usar un modelo ya entrenado | [H4](04.md) |
| ONNX | Un formato para pasar modelos de una herramienta a otra | [H4](04.md) |
| Lote | Varias preguntas calculadas a la vez | [H4](04.md) |
| Cuantizar | Guardar los pesos con menos bits | [H4](04.md) |
| Referencia | La solución tonta a la que hay que ganar | [H5](05.md) |

## Para seguir

* La guía de usuario de Polars, con ejemplos en Python y en Rust.
* La guía de PyO3 y la de `maturin`.
* *Neural Networks: Zero to Hero*, de Andrej Karpathy, en vídeo. El capítulo H3 es primo hermano de su `micrograd`.
* El repositorio de Candle, con ejemplos de modelos grandes.
* `burn`, otra biblioteca de Rust para entrenar, y `ort`, que usa el motor ONNX Runtime de Microsoft.

---

[Todos los itinerarios](../README.md) · [Empezar el capítulo H1](01.md)
