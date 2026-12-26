# Repaso de entrada a la etapa 2

[Libro](../../README.md) · [Etapa 2](../README.md) · [Mapa](../../MAPA.md)

> **Pregunta de partida.** ¿Tengo lo necesario para empezar por este tomo?
>
> **Al terminar podrás** leer una función de Rust, seguir el rastro de un dato prestado y ejecutar un proyecto pequeño. Es todo lo que piden los niveles 4 a 7.

Este tomo se puede leer sin haber leído el anterior, siempre que ya sepas programar un poco. Si vienes de la etapa 1, haz solo la prueba: tardarás diez minutos y sabrás si algo se ha oxidado.

## La prueba

Contesta en papel. Las respuestas están al final.

**1.** ¿Qué imprime?

```rust
fn cambio(pagado: u32, precio: u32) -> Option<u32> {
    if pagado < precio {
        return None;
    }
    Some(pagado - precio)
}

fn main() {
    println!("{:?} {:?}", cambio(500, 320), cambio(100, 320));
}
```

**2.** ¿Cuál de estas tres funciones deja a quien llama sin su texto? `fn a(t: &str)`, `fn b(t: String)`, `fn c(t: &mut String)`.

**3.** ¿Por qué no compila?

```rust
fn main() {
    let mut turnos = vec![String::from("Ana"), String::from("Luis")];
    let primero = &turnos[0];
    turnos.push(String::from("Marta"));
    println!("{primero}");
}
```

```text
error[E0502]: cannot borrow `turnos` as mutable because it is also borrowed as immutable
 --> examples\prueba.rs:4:5
  |
3 |     let primero = &turnos[0];
  |                    ------ immutable borrow occurs here
4 |     turnos.push(String::from("Marta"));
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ mutable borrow occurs here
5 |     println!("{primero}");
  |                ------- immutable borrow later used here
```

**4.** ¿Qué orden ejecuta las pruebas de un proyecto?

**5.** ¿Qué hace el `?` en `let n = texto.parse::<u32>()?;`?

| Aciertos | Qué hacer |
|---|---|
| 5 | Empieza el [nivel 4](../nivel-4/README.md) |
| 3 o 4 | Lee abajo el apartado del fallo |
| Menos de 3 | Lee este capítulo entero con el teclado delante. Si aún así te cuesta, la [etapa 1](../../etapa-1/README.md) te lo explica paso a paso |

## 1. Leer una función

```rust
fn media(notas: &[u32]) -> Option<u32> {
    if notas.is_empty() {
        return None;
    }
    let mut suma = 0;
    for nota in notas {
        suma += nota;
    }
    Some(suma / notas.len() as u32)
}

fn main() {
    let notas = vec![7, 9, 5];
    match media(&notas) {
        Some(m) => println!("Media de {} notas: {m}", notas.len()),
        None => println!("Sin notas"),
    }
}
```

```text
Media de 3 notas: 7
```

De fuera hacia dentro:

| Trozo | Se lee |
|---|---|
| `fn media` | Una función llamada `media` |
| `(notas: &[u32])` | Recibe prestada una lista de enteros sin signo |
| `-> Option<u32>` | Devuelve quizá un número |
| `return None;` | Sale antes de tiempo: no hay media |
| `let mut suma` | Una variable que podrá cambiar |
| `for nota in notas` | Repite una vez por cada elemento |
| `Some(suma / …)` | Sin punto y coma: es el resultado |

La última es la que más despista. En Rust, la expresión final de un bloque **es su valor**. Con un punto y coma detrás, el valor se descartaría y la función no devolvería nada.

`match` compara un valor con varias formas y ejecuta la que encaja. `Option` tiene dos: `Some(valor)` y `None`. En el [capítulo 6 del nivel 4](../nivel-4/06.md) lo estudiarás a fondo.

Los tipos que verás constantemente:

| Tipo | Qué guarda |
|---|---|
| `u32`, `u64`, `usize` | Enteros sin signo. `usize` se usa para posiciones y tamaños |
| `i32`, `i64` | Enteros con signo |
| `f64` | Decimales aproximados |
| `bool`, `char` | Verdadero o falso, y un carácter |
| `String` y `&str` | Texto propio y texto prestado |
| `Vec<T>` y `&[T]` | Lista propia y vista de una lista |

## 2. Prestar un dato

Cada dato tiene **un dueño**, la variable que lo guarda. Cuando el dueño se va, el dato se libera. No hay recolector de basura ni hace falta liberar a mano. A cambio, hay que tener claro quién es el dueño en cada momento.

```rust
fn mirar(texto: &str) -> usize {
    texto.chars().count()
}

fn cambiar(texto: &mut String) {
    texto.push('!');
}

fn quedarse(texto: String) -> String {
    texto.to_uppercase()
}

fn main() {
    let mut saludo = String::from("hola");
    println!("{}", mirar(&saludo));
    cambiar(&mut saludo);
    println!("{saludo}");
    let grito = quedarse(saludo);
    println!("{grito}");
}
```

```text
4
hola!
HOLA!
```

| Escribes | Significa | Después |
|---|---|---|
| `mirar(&saludo)` | Te lo enseño | Sigo teniéndolo igual |
| `cambiar(&mut saludo)` | Te dejo modificarlo | Sigo teniéndolo, cambiado |
| `quedarse(saludo)` | Te lo doy | Ya no lo tengo |

Si intentas usar `saludo` tras la última llamada, el compilador responde con E0382, «borrow of moved value». Los números, los `bool` y los `char` son una excepción cómoda: se **copian** en vez de moverse.

Y la regla que gobierna los préstamos:

> En cada momento puede haber muchos que leen o uno que escribe, nunca las dos cosas.

Eso explica la pregunta 3. `primero` está leyendo dentro de la lista, y `push` necesita escribir en ella. Al añadir, la lista podría mudarse a otro lugar de la memoria y `primero` apuntaría a una casa vacía. Se arregla mostrando `primero` antes del `push`, porque un préstamo termina en su **último uso**.

## 3. Ejecutar un proyecto

Necesitas Rust instalado. Compruébalo en PowerShell:

```powershell
rustc --version
cargo --version
```

Si alguna orden no se reconoce, instala Rust con el programa oficial de <https://rustup.rs> y abre una terminal nueva.

Cada nivel de este tomo es un proyecto de Cargo con la misma forma:

```text
nivel-4
├─ Cargo.toml      ficha del proyecto
├─ src             biblioteca y programa del capítulo final
├─ examples        un programa por capítulo
└─ tests           pruebas
```

| Quieres | Escribe |
|---|---|
| Ejecutar el programa principal | `cargo run --quiet` |
| Ejecutar el ejemplo `ficha` | `cargo run --quiet --example ficha` |
| Comprobar si compila, sin ejecutar | `cargo check` |
| Ejecutar las pruebas | `cargo test` |
| Pedir consejos de estilo | `cargo clippy` |
| Ordenar los espacios del código | `cargo fmt` |

Una prueba es una función marcada con `#[test]` que afirma algo:

```rust
fn doble(n: u32) -> u32 {
    n * 2
}

#[test]
fn dobla() {
    assert_eq!(doble(4), 8);
}

fn main() {
    println!("{}", doble(4));
}
```

`cargo test` ejecuta todas y te dice cuál no se cumple. Si `assert_eq!` recibe dos valores distintos, los enseña.

### Cómo leer un error

Mira de nuevo el error de la pregunta 3. Tiene cuatro partes, y conviene leerlas en este orden:

1. **La primera línea**, con su código. `rustc --explain E0502` muestra una explicación larga.
2. **La marca con `^^^^`**: dónde está el problema.
3. **Las marcas con `----`**: qué otras líneas participan.
4. **`help`**, si aparece: una propuesta. Suele acertar con la sintaxis y no siempre con tu intención.

Corrige siempre **el primer error** y vuelve a compilar. Los demás suelen ser consecuencia suya.

## 4. Cuando algo puede fallar

`"12".parse::<u32>()` devuelve un `Result`: `Ok(12)` si va bien o `Err(motivo)` si no. El signo `?` abrevia lo más habitual: si es `Ok`, saca el valor y sigue. Si es `Err`, sale de la función devolviendo el error.

```rust
use std::num::ParseIntError;

fn sumar(a: &str, b: &str) -> Result<u32, ParseIntError> {
    let a = a.parse::<u32>()?;
    let b = b.parse::<u32>()?;
    Ok(a + b)
}

fn main() {
    println!("{:?}", sumar("2", "3"));
    println!("{:?}", sumar("2", "tres"));
}
```

```text
Ok(5)
Err(ParseIntError { kind: InvalidDigit })
```

Es suficiente para empezar. El [capítulo 7 del nivel 4](../nivel-4/07.md) lo desarrolla.

## Taller de entrada

Escribe una función `resumen(texto: &str) -> Option<(usize, usize)>` que devuelva cuántas palabras tiene un texto y cuántas letras tiene la más larga. Un texto sin palabras da `None`. Pista: `texto.split_whitespace()` recorre las palabras.

<details>
<summary>Ver la solución razonada</summary>

```rust
fn resumen(texto: &str) -> Option<(usize, usize)> {
    let mut palabras = 0;
    let mut maximo = 0;
    for palabra in texto.split_whitespace() {
        palabras += 1;
        maximo = maximo.max(palabra.chars().count());
    }
    if palabras == 0 {
        return None;
    }
    Some((palabras, maximo))
}

fn main() {
    println!("{:?}", resumen("Rust presta y no copia"));
    println!("{:?}", resumen("   "));
}
```

```text
Some((5, 6))
None
```

Recibe `&str` porque solo mira. Devuelve `Option` porque «la palabra más larga de ninguna» no es cero, es una pregunta sin respuesta. Si lo has resuelto así o parecido, estás listo.

</details>

<details>
<summary>Respuestas de la prueba inicial</summary>

1. `Some(180) None`.
2. `b`. Recibe el `String` y se convierte en su dueña.
3. `primero` mira dentro de la lista mientras `push` intenta modificarla.
4. `cargo test`.
5. Si hay un número lo guarda en `n`. Si no, termina la función y devuelve el error.

</details>

---

[Etapa 2](../README.md) · [Empezar el nivel 4](../nivel-4/README.md)
