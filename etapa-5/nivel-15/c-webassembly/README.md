# Itinerario C · WebAssembly y web

[Libro](../../../README.md) · [Etapa 5](../../README.md) · [Todos los itinerarios](../README.md) · [Empezar el capítulo C1](01.md)

El navegador es el programa más instalado del mundo, y durante veinte años solo entendió un lenguaje. **WebAssembly** le enseñó otro: un código máquina inventado, rápido y encerrado, que puede salir de Rust.

Y resultó que esa caja cerrada sirve también lejos del navegador. Es una de las mejores formas de ejecutar código ajeno sin fiarse de él. Verás las dos caras.

## Qué necesitas saber al entrar

1. ¿Qué es un `crate-type` y qué diferencia hay entre `rlib` y `cdylib`?
2. ¿Qué significa `extern "C"`?
3. ¿Qué hace un cierre `move`?
4. ¿Qué devuelve una función `async` al llamarla?

**Respuestas.** 1. El formato en que se compila una biblioteca. `rlib` es para otros programas de Rust y `cdylib` para el exterior. 2. Que la función se llama con las reglas de C, que entiende todo el mundo. 3. Se queda con lo que captura en vez de tomarlo prestado. 4. Un futuro que aún no ha hecho nada.

No hace falta saber JavaScript. Las pocas líneas que aparecen se explican.

## Índice

- [C1. La máquina de WebAssembly](01.md) · ¿Qué ejecuta un navegador?
- [C2. Rust y JavaScript](02.md) · ¿Cuánto cuesta cruzar la frontera?
- [C3. Interfaces reactivas](03.md) · ¿Quién actualiza la pantalla?
- [C4. Componentes y servidor](04.md) · ¿Cómo ejecuto extensiones ajenas?
- [C5. Proyecto · Editor de imágenes](05.md) · ¿Puedo defender mis decisiones?

## Preparar el taller

```powershell
rustup target add wasm32-unknown-unknown wasm32-wasip2
cargo install --locked trunk
cargo install --locked wasm-bindgen-cli --version 0.2.131
winget install --id OpenJS.NodeJS.LTS
```

| Herramienta | Para qué | Capítulos |
|---|---|---|
| Los dos destinos | Compilar para el navegador y para fuera de él | Todos |
| Node.js | Ejecutar JavaScript en la terminal | C1 y C2 |
| `wasm-bindgen` | Generar el puente entre los dos lenguajes | C2 |
| `trunk` | Construir una página y servirla mientras la editas | C3 y C5 |

La versión de `wasm-bindgen-cli` debe ser **exactamente** la misma que la del `Cargo.toml`. Los dos lados del puente se diseñan juntos.

```powershell
Set-Location X:\rust\etapa-5\nivel-15\c-webassembly
$destino = Join-Path $HOME ("rust-15c-" + [guid]::NewGuid().ToString())
New-Item -ItemType Directory -Path $destino
Copy-Item -Path minimo,puente,lista,extensiones,editor,examples -Destination $destino -Recurse
Set-Location -LiteralPath $destino
```

Son cinco proyectos independientes, uno por capítulo, y una carpeta `examples` con un programa suelto. Entra en la carpeta de cada uno antes de usarlo.

## Glosario del itinerario

| Término | En pocas palabras | Capítulo |
|---|---|---|
| Módulo | Un archivo `.wasm` con funciones y una memoria | [C1](01.md) |
| Memoria lineal | Un único `Vec<u8>` donde vive todo el programa | [C1](01.md) |
| Importación | Algo que el módulo pide a quien lo ejecuta | [C1](01.md) |
| Frontera | El punto donde un lenguaje llama al otro | [C2](02.md) |
| Señal | Un valor que sabe quién lo está usando | [C3](03.md) |
| Componente | Pieza de interfaz, en C3. Módulo con tipos ricos, en C4 | [C3](03.md), [C4](04.md) |
| DOM | El árbol de elementos de una página | [C3](03.md) |
| WASI | Interfaces estándar para archivos, reloj y red | [C4](04.md) |
| WIT | Idioma para describir qué ofrece y qué pide un componente | [C4](04.md) |
| Combustible | Presupuesto de instrucciones | [C4](04.md) |

## Para seguir

* La guía de `wasm-bindgen` y el libro de Leptos, ambos en inglés y gratuitos.
* La documentación de Wasmtime y la del modelo de componentes.
* La especificación de WebAssembly es sorprendentemente legible.

---

[Todos los itinerarios](../README.md) · [Empezar el capítulo C1](01.md)
