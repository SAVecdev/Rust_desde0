# Empieza aquí · Tu primer programa en Rust

[Libro](../../README.md) · [Etapa](../README.md) · [Mapa](../../MAPA.md)

Al terminar este capítulo habrás escrito un programa y lo habrás ejecutado en tu computadora. No necesitas saber nada de programación. Te basta con saber abrir una carpeta, escribir con el teclado y guardar un archivo.

Vas a ir por cuatro paradas:

1. Entender qué es un programa, con papel y sin tocar la computadora.
2. Saber qué es Rust y por qué vale la pena aprenderlo.
3. Instalar las herramientas.
4. Escribir, compilar y ejecutar. Después, romper el programa a propósito y arreglarlo.

Puedes repartirlo en varios días. La parada más lenta es la instalación en Windows, porque descarga bastante. Empiézala con buena conexión y espacio libre en el disco.

**Cómo leer este capítulo.** Cuando veas la palabra **Predice**, para y responde antes de seguir. Equivocarte ahí es útil: te enseña qué parte de tu idea hay que cambiar. Leer sin predecir da la sensación de entender, pero esa sensación se va cuando te quedas a solas con el teclado.

## 1. Qué es un programa

Un **programa** es una lista de instrucciones que una computadora puede seguir. El navegador, un juego y la calculadora del teléfono son listas de instrucciones. Son muy largas, pero son listas.

### Haz de computadora durante un minuto

Toma papel y lápiz. Sigue estas instrucciones al pie de la letra, sin añadir nada tuyo:

1. Dibuja un cuadrado.
2. Dibuja un triángulo encima.
3. Dibuja una puerta.

**Predice:** si otra persona sigue la misma lista, ¿hará el mismo dibujo?

Casi seguro que no. Quizá dibujaste una casa, porque reconociste la intención. Pero la lista nunca dice «casa». Tampoco dice de qué tamaño es el cuadrado, ni si «encima» significa sobre el borde o tapándolo, ni dónde va la puerta. Tú rellenaste esos huecos con sentido común.

La computadora no los rellena. Hace lo que dice la instrucción, en el orden en que aparece, y nada más. De ahí salen dos ideas que te acompañarán todo el libro:

- **El orden importa.** Si pides la puerta antes que el cuadrado, no hay pared donde ponerla.
- **La precisión importa.** Lo que no está escrito, no ocurre.

### Por qué nos sirve algo tan literal

Puede parecer un defecto, pero es la razón por la que las computadoras son útiles. Como no interpretan, repiten lo mismo un millón de veces sin cansarse ni cambiar de opinión. Si la instrucción es correcta, el resultado es correcto siempre. Si está mal, el error también se repite siempre igual, y por eso se puede encontrar.

Piensa en una receta. Quien cocina con experiencia lee «sal al gusto» y sabe qué hacer. Una máquina que embotella salsa necesita «4 gramos». Programar consiste en convertir «sal al gusto» en «4 gramos».

## 2. Qué es Rust

**Rust** es un lenguaje de programación: un conjunto de palabras y reglas para escribir instrucciones que una computadora pueda llegar a seguir.

### Por qué no le hablamos en español

Mira esta frase: «Vi a Ana con el telescopio». ¿Quién tenía el telescopio? En una charla lo aclaras preguntando. Una computadora no pregunta, así que necesita un idioma donde cada frase tenga un solo significado. Por eso existen los lenguajes de programación.

En el otro extremo está el idioma propio de la máquina, el **código máquina**, hecho de números. La computadora lo sigue directamente, pero para una persona es agotador leerlo. Rust queda en medio: lo bastante claro para ti y lo bastante exacto para poder traducirlo.

### El compilador: quien traduce y revisa

El traductor se llama **compilador**. Toma el texto que escribiste, que se llama **código fuente**, y produce un archivo que la computadora puede ejecutar, el **ejecutable**. Hacer esa traducción se llama **compilar**. Poner en marcha el resultado se llama **ejecutar**.

```text
Código fuente  ───────>  Compilador  ───────>  Ejecutable
el texto que             revisa y              el programa
escribes                 traduce               ya traducido
     ^                       │                      │
     │                 si algo no cumple       lo ejecutas
     │                       v                      v
     └── corriges ─── Mensaje de error        Resultado
         y repites    dice dónde y por qué    en pantalla
```

Fíjate en la flecha que vuelve hacia atrás. El compilador de Rust no traduce a ciegas. Antes comprueba que el texto cumpla las reglas, y si algo falla, no entrega el programa: te explica qué encontró y dónde.

Imagina a quien revisa los planos de un edificio antes de la obra. Que te devuelva un plano con una nota en rojo molesta. Descubrir el fallo con gente viviendo dentro es mucho peor. El compilador de Rust es esa persona, y es famoso por ser estricto.

**Predice:** si el compilador acepta tu programa, ¿significa que hace lo que tú querías?

No. Quien revisa los planos sabe si la casa se sostiene, pero no si querías tres dormitorios o dos. Si pides mostrar «Hola» y querías «Adiós», el compilador no puede saberlo. Comprobar el resultado sigue siendo tarea tuya.

### Para qué se usa y por qué aprenderlo

Rust se usa para programas que tienen que ser rápidos y fiables: partes de sistemas operativos y navegadores, servidores, herramientas de terminal, juegos o pequeños aparatos electrónicos. Tres motivos explican su interés:

- **Es rápido.** El trabajo de traducir se hace antes, no mientras el programa funciona.
- **Evita familias enteras de errores.** Muchos fallos de memoria, que en otros lenguajes aparecen cuando el programa ya está en uso, Rust los rechaza al compilar. Más adelante verás cómo.
- **Explica sus quejas.** Sus mensajes de error suelen señalar el punto exacto y proponer un arreglo.

También tiene un precio. Al principio Rust te dirá que no más a menudo que otros lenguajes. Este libro cuenta con ello: vas a aprender a leer esos avisos desde el primer día, y entonces dejan de ser un muro y pasan a ser una ayuda.

## 3. Instalar Rust

Vas a instalar tres herramientas, pero con un solo instalador. Conviene saber para qué sirve cada una antes de verlas en pantalla:

| Nombre | Qué hace | Se parece a |
| --- | --- | --- |
| `rustup` | Instala Rust y lo mantiene actualizado | Quien trae las herramientas al taller |
| `rustc` | Es el compilador: revisa y traduce | Quien revisa los planos y construye |
| `cargo` | Crea proyectos y llama al compilador por ti | Quien dirige la obra |

En el día a día casi solo hablarás con `cargo`.

### Primero, la terminal

La **terminal** es una ventana donde das órdenes escribiendo en lugar de pulsar botones. La usamos porque una orden escrita es exacta: este libro puede decirte «escribe esto» y obtendrás lo mismo que aquí. Con botones, cada versión del sistema los coloca en un sitio distinto.

- **Windows:** abre el menú Inicio, escribe `PowerShell` y pulsa Intro.
- **macOS:** pulsa Comando + Espacio, escribe `Terminal` y pulsa Intro.
- **Linux:** busca «Terminal» en el menú de aplicaciones.

Verás un texto corto y un cursor esperando. En Windows se parece a `PS C:\Users\Ines>`. Ese texto se llama **indicador** y te dice en qué carpeta estás. No lo escribas: escribe solo las órdenes que aparecen en los bloques de este libro y pulsa Intro al final de cada una.

Es normal sentir respeto por esta ventana la primera vez. Las órdenes de este capítulo solo crean carpetas y archivos nuevos o muestran información.

### Instalar en Windows

1. Abre en tu navegador la página oficial, [rust-lang.org/tools/install](https://rust-lang.org/tools/install/). Usa siempre esta dirección, porque un instalador descargado de otro sitio puede no ser el auténtico.
2. Descarga `rustup-init.exe`. Casi todas las computadoras con Windows usan la versión **x64**. Si dudas, míralo en Configuración, Sistema, Acerca de, en «Tipo de sistema».
3. Abre el archivo descargado. Aparecerá una ventana de terminal con texto en inglés.
4. Si te faltan las herramientas de Microsoft, verás un aviso que empieza por `Rust requires the Microsoft C++ build tools`. Escribe `1` y pulsa Intro para elegir `Quick install via the Visual Studio Community installer`. Es gratuito para uso personal, académico y de código abierto. Sigue sus pasos hasta el final y vuelve a la ventana de Rust.
5. Cuando aparezca `1) Proceed with standard installation (default - just press enter)`, pulsa Intro.
6. Espera hasta leer `Rust is installed now. Great!`. Después cierra esa ventana.

**Por qué Rust pide algo de Microsoft.** El compilador traduce tu código por piezas. Falta alguien que las una con las piezas propias de Windows en un único archivo. Ese programa se llama **enlazador**, y en Windows lo aporta Microsoft. Si te saltas el paso 4, Rust se instala, pero falla al construir tu primer programa.

### Instalar en macOS o Linux

1. Copia esta orden en la terminal y pulsa Intro. Descarga el instalador oficial y lo pone en marcha:

   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   ```
2. Cuando aparezca `1) Proceed with standard installation (default - just press enter)`, pulsa Intro.
3. Espera hasta leer `Rust is installed now. Great!` y cierra la terminal.
4. Instala el enlazador si no lo tienes. En macOS, escribe `xcode-select --install`. En Ubuntu, escribe `sudo apt install build-essential`.

### Comprobar que funciona

Abre una terminal **nueva**. Este detalle importa: la terminal aprende dónde están los programas al abrirse, así que una que ya estaba abierta todavía no conoce Rust.

Escribe estas dos órdenes, una cada vez:

```bash
rustc --version
cargo --version
```

La respuesta tendrá esta forma:

```text
rustc 1.101.0 (4fe83d837 2026-12-22)
cargo 1.101.0 (6b5fa4792 2026-12-16)
```

Tus números pueden ser mayores, y eso está bien. Rust publica una versión nueva cada seis semanas y conserva la compatibilidad, así que los ejemplos del libro seguirán funcionando. Cuando quieras ponerte al día, escribe `rustup update`.

| Si ves esto | Qué ocurre | Qué hacer |
| --- | --- | --- |
| Dos líneas con números de versión | Rust está instalado | Sigue con la sección 4 |
| «no se reconoce como nombre de un cmdlet» o `command not found` | La terminal no encuentra Rust | Ciérrala y abre otra. Si sigue igual, reinicia la computadora |
| Lo mismo después de reiniciar | La instalación no terminó | Vuelve a abrir el instalador y lee sus mensajes |

## 4. Tu primer programa

### Paso 1. Prepara un lugar para tus programas

En la terminal, escribe estas tres órdenes, una cada vez:

```bash
cd $HOME
mkdir mis-programas
cd mis-programas
```

`cd` significa «cambiar de carpeta» y `$HOME` es tu carpeta personal. `mkdir` crea una carpeta. Así que has ido a tu carpeta personal, has creado `mis-programas` y has entrado en ella. Son las mismas acciones que harías con el ratón, pero escritas.

**Para qué sirve esto.** La terminal siempre está «dentro» de una carpeta, y las órdenes actúan ahí. Si sabes dónde estás, sabes dónde aparecerán tus archivos. Míralo en el indicador: ahora debe terminar en `mis-programas`.

### Paso 2. Pide a Cargo un proyecto nuevo

```bash
cargo new hola
cd hola
```

Cargo responde algo como `Creating binary (application) hola package`. Ha creado la carpeta `hola` con lo necesario para empezar:

```text
hola
├── Cargo.toml
└── src
    └── main.rs
```

- `Cargo.toml` es la ficha del proyecto: su nombre, su versión y la edición de Rust que usa.
- `src` guarda tu código. El nombre viene de *source*, «fuente».
- `main.rs` es el archivo donde escribirás. Los archivos de Rust terminan en `.rs`.

Si miras la carpeta con el explorador de archivos, quizá veas también `.gitignore`. Déjalo ahí; por ahora no lo necesitas.

**Qué es la edición.** En `Cargo.toml` verás `edition = "2024"`. Cada pocos años Rust reúne sus cambios de reglas en una edición, como un diccionario que se reedita. La de 2024 es la más reciente, y Cargo la elige por ti.

### Paso 3. Ejecuta antes de tocar nada

Cargo ya dejó escrito un programa mínimo. Ponlo en marcha:

```bash
cargo run
```

```text
   Compiling hola v0.1.0 (C:\Users\Ines\mis-programas\hola)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.25s
     Running `target\debug\hola.exe`
Hello, world!
```

**Acabas de compilar y ejecutar un programa en Rust.** La última línea la escribió tu programa. Las tres anteriores las escribió Cargo para contarte qué hacía:

- `Compiling`: está revisando y traduciendo tu código.
- `Finished`: la traducción terminó bien.
- `Running`: está ejecutando el resultado.

Las rutas y los tiempos serán distintos en tu computadora. «Hello, world!» significa «¡Hola, mundo!» y es el saludo con el que tradicionalmente se estrena un lenguaje. Tiene un motivo práctico: si ese texto aparece, sabes que todo está bien instalado, de principio a fin.

### Paso 4. Mira el código por dentro

Abre el archivo con un editor de texto. En Windows, el Bloc de notas sirve para empezar:

```powershell
notepad src\main.rs
```

En macOS puedes usar `open -e src/main.rs`. En Linux, abre el archivo con el editor de texto de tu sistema. No uses Word: añade información de formato que el compilador no entiende.

Verás tres líneas:

```rust
fn main() {
    println!("Hello, world!");
}
```

Cada signo está ahí por algo:

| Escrito | Qué significa | Para qué hace falta |
| --- | --- | --- |
| `fn` | «Aquí empieza una función», un grupo de instrucciones con nombre | Para agrupar pasos que van juntos |
| `main` | El nombre del grupo; en inglés, «principal» | Rust busca siempre este nombre para saber por dónde empezar |
| `()` | Aquí irían los datos que recibe la función | Vacío: `main` no necesita ninguno |
| `{` y `}` | Principio y fin del grupo | Para saber qué instrucciones pertenecen a `main` |
| `println!` | «Muestra esta línea en pantalla» | Sin ella, el programa funcionaría en silencio |
| `"…"` | Principio y fin de un texto | Para distinguir el texto de las instrucciones |
| `;` | Fin de la instrucción | Para separar una instrucción de la siguiente, como el punto en una frase |

El signo `!` de `println!` indica que es una **macro**, una herramienta que escribe código por ti. Más adelante aprenderás a crearlas. Por ahora, recuerda que el signo forma parte del nombre.

Los cuatro espacios antes de `println!` son para las personas. El programa funciona sin ellos, pero así se ve de un vistazo qué está dentro de `main`.

### Paso 5. Hazlo tuyo

Cambia el contenido para que quede así, con tu nombre en lugar de Inés:

```rust
fn main() {
    println!("Me llamo Inés.");
    println!("Estoy aprendiendo Rust.");
    println!("Este es mi primer programa.");
}
```

**Guarda el archivo** con Ctrl + S (Comando + S en macOS). Vuelve a la terminal.

**Predice:** ¿cuántas líneas aparecerán y en qué orden?

Ejecuta `cargo run` otra vez:

```text
Me llamo Inés.
Estoy aprendiendo Rust.
Este es mi primer programa.
```

Tres instrucciones, tres líneas, de arriba abajo. Es la misma regla del dibujo: el orden de la lista es el orden de los hechos. A partir de aquí mostraremos solo lo que escribe tu programa, sin las líneas de Cargo.

El ciclo que acabas de hacer es el de cualquier persona que programa: **escribir, guardar, ejecutar, mirar**. Lo repetirás miles de veces.

### Paso 6. Texto o cálculo

Cambia el programa por este:

```rust
fn main() {
    println!("2 + 3");
    println!("{}", 2 + 3);
}
```

**Predice** qué mostrará cada línea. Después ejecútalo.

```text
2 + 3
5
```

La primera instrucción lleva la suma entre comillas. Para Rust eso es texto, y lo copia tal cual, igual que copiaría «hola». En la segunda, `2 + 3` está fuera de las comillas, así que Rust la calcula. Las llaves `{}` son un hueco: marcan dónde colocar el resultado dentro del texto.

Puedes escribir palabras alrededor del hueco. `println!("Total: {}", 2 + 3);` muestra `Total: 5`.

### Paso 7. Notas para personas

Cuando una línea contiene `//`, Rust ignora lo que viene detrás. Se llama **comentario**:

```rust
fn main() {
    // Este mensaje saluda a quien abre el programa.
    println!("¡Hola!");
    // println!("Esta línea no se ejecuta.");
    println!();
    println!("Hasta luego.");
}
```

```text
¡Hola!

Hasta luego.
```

Los comentarios sirven para explicar el porqué de algo a quien lea el código, y esa persona sueles ser tú unos meses después. También permiten desactivar una instrucción sin borrarla, como en la cuarta línea. Además, `println!()` sin nada dentro deja una línea en blanco.

### Paso 8. Separa compilar de ejecutar

`cargo run` hace dos trabajos seguidos. Vale la pena verlos por separado una vez. Primero, solo compila:

```bash
cargo build
```

Tu programa no ha saludado, porque nadie lo ha ejecutado. Pero el ejecutable ya existe, dentro de la carpeta `target`. Arráncalo tú:

- Windows: `.\target\debug\hola.exe`
- macOS y Linux: `./target/debug/hola`

Ahora haz un experimento. Cambia un mensaje en `main.rs`, guarda y arranca ese mismo ejecutable **sin** compilar.

**Predice:** ¿verás el mensaje nuevo o el antiguo?

Verás el antiguo. El ejecutable es una traducción hecha antes de tu cambio, y no se entera de que el original es distinto. Es como un libro ya impreso: corregir el manuscrito no cambia los ejemplares de la librería. Hay que volver a imprimir, es decir, a compilar.

Por eso usarás `cargo run` casi siempre. Compila si hace falta y luego ejecuta, así que nunca te quedas mirando una versión vieja.

## 5. Rómpelo a propósito

Tarde o temprano verás un mensaje de error. Es mejor que el primero lo provoques tú, cuando sabes exactamente qué has cambiado.

Un error de compilación no estropea nada. Tu archivo sigue ahí y la computadora también. Solo significa que el compilador se detuvo antes de crear el programa.

### Cómo leer un mensaje de error

Quita el punto y coma de la primera instrucción:

```rust
fn main() {
    println!("Me llamo Inés.")
    println!("Estoy aprendiendo Rust.");
}
```

Guarda y ejecuta `cargo run`:

```text
error: expected `;`, found `println`
 --> src\main.rs:2:31
  |
2 |     println!("Me llamo Inés.")
  |                               ^ help: add `;` here
3 |     println!("Estoy aprendiendo Rust.");
  |     ------- unexpected token
```

No intentes entenderlo todo de golpe. Hazle tres preguntas, en este orden:

1. **¿Qué pasa?** Lo dice la primera línea: `expected ;, found println`. «Esperaba un punto y coma y encontré println».
2. **¿Dónde?** En la línea de la flecha: archivo `src\main.rs`, línea 2, columna 31. El signo `^` señala el punto exacto.
3. **¿Qué propone?** Busca la palabra `help`: `add ; here`, «añade ; aquí».

Pon el punto y coma, guarda y ejecuta. Acabas de arreglar tu primer error. Los mensajes están en inglés, pero se repiten mucho, y con una docena de palabras te defenderás. Tienes las principales en el glosario del final.

**Por qué no lo arregla solo, si sabe qué falta.** Porque está suponiendo. Suele acertar, pero no conoce tu intención, y un programa que cambia tu código sin avisar sería peor que uno que pregunta. En el ejercicio 4 verás una sugerencia que no es la que quieres.

### Los errores más frecuentes al empezar

Provoca cada uno, lee el mensaje con las tres preguntas y arréglalo.

| Qué escribiste mal | Qué dice Rust | Cómo se arregla |
| --- | --- | --- |
| `println("Hola");` | `` cannot find function `println` `` | Falta `!` después de `println` |
| `println!("Hola);` | `unterminated double quote string` | Falta cerrar las comillas |
| `println!("Hola";` | `mismatched closing delimiter` | Falta cerrar el paréntesis |
| Olvidaste la `}` final | `this file contains an unclosed delimiter` | Añade `}` en la última línea |
| `fn Main()` | `` `main` function not found `` | Escribe `main` en minúsculas: para Rust son nombres distintos |
| `println!(2 + 3);` | `format argument must be a string literal` | Escribe `println!("{}", 2 + 3);` |
| Comillas curvas `“Hola”` | `unknown start of token` | Usa comillas rectas `"`; suele pasar al copiar de Word o de una web |

Fíjate en el caso de la comilla sin cerrar. El compilador marca desde la comilla hasta el final del archivo, porque para él todo eso sigue siendo texto. A veces el error está un poco **antes** de donde se nota. Si la línea señalada te parece correcta, mira la anterior.

### Problemas que no están en tu código

| Qué ves | Por qué ocurre | Qué hacer |
| --- | --- | --- |
| `` could not find `Cargo.toml` `` | La terminal está en una carpeta que no es la del proyecto | Escribe `cd $HOME/mis-programas/hola` y repite |
| El programa muestra el mensaje antiguo | No guardaste el archivo | Guarda con Ctrl + S y repite `cargo run` |
| `destination … already exists` | Ya hay una carpeta con ese nombre | Elige otro nombre, o entra en la que ya existe |
| ``invalid character ` ` in package name`` | El nombre del proyecto lleva un espacio | Usa un guion: `mi-programa` |
| ``linker `link.exe` not found`` | Faltan las herramientas de Microsoft | Vuelve al paso 4 de la instalación en Windows |

Si aparecen varios errores a la vez, arregla **el primero** y vuelve a ejecutar. Los demás suelen ser consecuencia suya y a menudo desaparecen solos.

## 6. Ejercicios

Intenta cada uno antes de mirar la solución. Si te atascas, escribe qué esperabas y qué ocurrió: muchas veces la respuesta aparece al escribirlo.

**Ejercicio 1. Ordena los pasos.** Pon en orden: ejecutar, guardar, escribir el código, compilar. ¿Qué dos pasos hace `cargo run` por ti?

**Ejercicio 2. Tu ficha.** Escribe un programa que muestre tu nombre, tu ciudad, una línea en blanco y algo que te guste.

**Ejercicio 3. Predice sin ejecutar.** ¿Qué muestra este programa?

```rust
fn main() {
    println!("RECIBO");
    println!("Pan: 2");
    println!("Leche: 3");
    // println!("Queso: 4");
    println!("Total: {}", 2 + 3);
}
```

**Ejercicio 4. Tres errores escondidos.** Este programa debería mostrar una lista de la compra. Arréglalo guiándote solo por los mensajes del compilador:

```rust
fn main() {
    printn!("Lista de la compra");
    println!("- pan")
    println!("- leche);
}
```

**Ejercicio 5. Dibuja.** Usa varias instrucciones `println!` para mostrar un árbol, una casa o lo que quieras con letras y signos. Evita de momento la barra invertida `\`, que tiene un significado especial.

**Ejercicio 6. Empieza de cero.** Sin mirar las órdenes, crea un proyecto llamado `despedida` dentro de `mis-programas` y haz que se despida. Si lo consigues, ya no dependes de este capítulo.

**Ejercicio 7. Explícalo.** Un amigo te dice: «Mi programa compila, así que está bien». ¿Qué le respondes? Pon un ejemplo.

## Soluciones

**Solución 1.** Escribir el código, guardar, compilar, ejecutar. `cargo run` hace los dos últimos. Guardar depende de ti: Cargo lee lo que hay en el disco, no lo que ves en el editor.

**Solución 2.** Una versión posible:

```rust
fn main() {
    println!("Nombre: Inés");
    println!("Ciudad: Mérida");
    println!();
    println!("Me gusta: la música");
}
```

**Solución 3.** El queso no aparece, porque su línea es un comentario:

```text
RECIBO
Pan: 2
Leche: 3
Total: 5
```

Fíjate en que el total no «sabe» nada del pan ni de la leche. Suma los dos números que escribiste en esa línea. Si cambias `Pan: 2` por `Pan: 10`, el total seguirá siendo 5. Evitar esa repetición es uno de los motivos por los que existen las variables, que verás en el [nivel 2](../nivel-2/01.md).

**Solución 4.** El compilador te lleva por este camino:

1. Primero solo se queja de la comilla que falta en `"- leche`. Mientras no sepa dónde acaba el texto, no puede revisar bien el resto.
2. Al arreglarla, aparecen dos errores: falta `;` detrás de `println!("- pan")` y no existe `printn!`.
3. Para `printn!`, Rust sugiere `print!`. **No es lo que quieres.** `print!` existe, pero no salta de línea, y el título quedaría pegado a «- pan». Lo que buscas es `println!`.

```rust
fn main() {
    println!("Lista de la compra");
    println!("- pan");
    println!("- leche");
}
```

La lección es que las sugerencias son pistas de alguien que no conoce tu objetivo. Léelas y decide tú.

**Solución 5.** Un árbol sencillo:

```rust
fn main() {
    println!("    *");
    println!("   ***");
    println!("  *****");
    println!("    |");
}
```

Los espacios dentro de las comillas sí cuentan, porque forman parte del texto.

**Solución 6.** Las órdenes son estas. Después editas `src\main.rs`, guardas y repites la última:

```bash
cd $HOME/mis-programas
cargo new despedida
cd despedida
cargo run
```

**Solución 7.** Que compile significa que cumple las reglas de Rust, no que haga lo que querías. Por ejemplo, `println!("Total: {}", 2 - 3);` compila sin problemas y muestra `Total: -1`, aunque quisieras sumar.

## Lo que ya sabes hacer

Marca lo que puedas hacer sin mirar atrás. Lo que quede sin marcar te dice qué sección repasar.

- [ ] Explicar con mis palabras qué es un programa y qué hace un compilador
- [ ] Crear un proyecto con `cargo new` y ejecutarlo con `cargo run`
- [ ] Decir para qué sirve cada signo de `fn main() { println!("Hola"); }`
- [ ] Mostrar un texto y el resultado de una suma
- [ ] Encontrar en un mensaje de error qué pasa, dónde y qué propone

## Glosario

| Palabra | Significado |
| --- | --- |
| Programa | Lista de instrucciones que una computadora puede seguir |
| Código fuente | El texto que escribe quien programa |
| Compilador | Programa que revisa el código fuente y lo traduce |
| Ejecutable | Archivo ya traducido, listo para ponerse en marcha |
| Terminal | Ventana donde se dan órdenes por escrito |
| Función | Grupo de instrucciones con nombre |
| Comentario | Nota para personas que Rust ignora; empieza por `//` |

**Palabras de los mensajes de error:**

| Inglés | Español |
| --- | --- |
| *expected … found …* | se esperaba … y se encontró … |
| *missing* | falta |
| *cannot find* | no se encuentra |
| *unclosed*, *unterminated* | sin cerrar |
| *unexpected* | inesperado |
| *help* | ayuda, sugerencia |
| *warning* | aviso: el programa funciona, pero algo merece revisión |

## Y ahora qué

Ya tienes un programa tuyo funcionando. El [nivel 0](../nivel-0/README.md) explica con papel y lápiz qué ocurre dentro de la computadora cuando lo ejecutas. Después, el [nivel 1](../nivel-1/README.md) vuelve a la instalación, a `rustc` y a Cargo con más detalle.

---

[Libro](../../README.md) · [Siguiente · Fundamentos de computación](../nivel-0/README.md) →
