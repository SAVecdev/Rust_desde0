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

## Cómo leer el primer programa

```rust
fn main() {
    // Un comentario explica una decisión al lector.
    let nombre = "Ana";
    println!("Hola, {nombre}");
}
```

`fn` indica que empieza la definición de una función. `main` es el punto por donde entra la ejecución de esta aplicación. Los paréntesis vacíos indican que no recibe parámetros declarados. Las llaves exteriores delimitan sus instrucciones. La sangría de cuatro espacios ayuda a leer qué está dentro del bloque. Desde `//` hasta el final de la línea hay un comentario. En un comentario de varias líneas puedes encerrar el texto entre `/*` y `*/`.

`let` asocia un nombre a un valor. Las comillas rectas delimitan el texto. `println!` es una macro que prepara una línea de salida. La exclamación distingue esta invocación de una llamada de función. Las llaves interiores de la plantilla se sustituyen por el valor del nombre. La línea resultante dice «Hola, Ana». La variante `println!("Hola, {}", nombre);` pone el valor en el primer hueco vacío. Para inspeccionar una estructura completa emplearemos `{:?}`. Cada punto y coma concluye una sentencia. El capítulo 2 explica por qué la última expresión de algunos bloques se escribe sin él.

### Prueba de entrada

1. ¿Qué ocurrirá si editas Ana por Luz sin guardar el archivo y ejecutas Cargo?
2. Si vendes tres de doce entradas, ¿qué dato conservarías para saber cuántas plazas tenía la sala inicialmente?
3. ¿Cómo sabrías si una venta se rechazó correctamente?

Comprueba tus respuestas. Cargo utiliza el archivo guardado. El aforo inicial debe seguir disponible aunque cambie la cantidad libre. Para verificar un rechazo observa tanto el mensaje como el saldo posterior. Estas tres ideas guiarán los talleres.

## Ruta de estudio

En cada sesión intenta predecir primero la salida y ejecuta después. Toma nota del primer punto donde tu predicción y la observación se separan. Los talleres tienen la respuesta plegada al final del capítulo.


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

- [9. Recorridos con for, rangos y acumuladores](09.md) · ¿Cómo puedes obtener un total y una posición recorriendo las ventas una sola vez?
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

La primera orden ejecuta las siete pruebas de los proyectos y cinco [pruebas de sesiones completas](tests/sesiones.rs). Cargo puede mostrar también grupos con cero pruebas. La segunda revisa el formato sin modificar los archivos. La tercera busca advertencias en todos los objetivos. Los componentes opcionales se instalan con `rustup component add rustfmt clippy` si faltan. Las pruebas de sesiones son material de comprobación para el docente. Los procesos y las colecciones que emplean se estudiarán en niveles posteriores.
