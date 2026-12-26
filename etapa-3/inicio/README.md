# Repaso de entrada a la etapa 3

[Libro](../../README.md) · [Etapa 3](../README.md) · [Mapa](../../MAPA.md)

> **Pregunta de partida.** ¿Sé quién posee cada dato antes de repartir el trabajo?
>
> **Al terminar podrás** leer un programa que procesa archivos, señalar al dueño de cada valor y decir qué partes podrían hacerse a la vez. Es lo que piden los niveles 8 a 10.

Hasta ahora tus programas hacían una cosa detrás de otra. En este tomo harán varias: contar palabras con ocho hilos, esperar a mil clientes, atender una web. Las reglas de propiedad que ya conoces son las que lo hacen posible sin sustos, así que conviene tenerlas frescas.

Puedes leer este tomo sin haber leído los anteriores si escribes Rust con soltura. La prueba te lo dirá en diez minutos.

## La prueba

Contesta en papel. Las respuestas están al final.

**1.** ¿Qué hace `move` aquí, y qué pasaría con `nombre` después?

```rust
fn main() {
    let nombre = String::from("Ana");
    let saludar = move || println!("Hola, {nombre}");
    saludar();
}
```

**2.** ¿Qué diferencia hay entre `Rc<T>` y `&T`?

**3.** Una función devuelve `Result<Vec<String>, io::Error>`. ¿Qué dos cosas puede hacer quien la llama con un `?` y qué necesita para poder escribirlo?

**4.** ¿Cuándo se ejecuta el `drop` de `b`?

```rust
struct Aviso(&'static str);

impl Drop for Aviso {
    fn drop(&mut self) {
        println!("adiós {}", self.0);
    }
}

fn main() {
    let _a = Aviso("a");
    {
        let _b = Aviso("b");
        println!("dentro");
    }
    println!("fuera");
}
```

**5.** ¿Por qué no compila?

```rust
fn main() {
    let mut total = 0;
    let mut sumar = |n: u32| total += n;
    println!("{total}");
    sumar(3);
}
```

```text
error[E0502]: cannot borrow `total` as immutable because it is also borrowed as mutable
 --> examples\prueba.rs:4:16
  |
3 |     let mut sumar = |n: u32| total += n;
  |                     -------- ----- first borrow occurs due to use of `total` in closure
  |                     |
  |                     mutable borrow occurs here
4 |     println!("{total}");
  |                ^^^^^ immutable borrow occurs here
5 |     sumar(3);
  |     ----- mutable borrow later used here
```

**6.** ¿Qué significa `T: Ord + Clone + 'static` en una función genérica?

| Aciertos | Qué hacer |
|---|---|
| 5 o 6 | Lee solo el apartado 1 y empieza el [nivel 8](../nivel-8/README.md) |
| 3 o 4 | Lee también el apartado de lo que fallaste |
| Menos de 3 | Lee el capítulo entero con el teclado delante. Si se te resiste, la [etapa 2](../../etapa-2/README.md) lo explica paso a paso |

## 1. El programa que vamos a repartir

Un programa lee varios textos, cuenta sus palabras y junta los totales. Todo ocurre en orden, con un solo hilo. Es el punto de partida del tomo.

```rust
use std::collections::HashMap;

type Conteo = HashMap<String, u32>;

fn contar(texto: &str) -> Conteo {
    let mut conteo = Conteo::new();
    for palabra in texto.split_whitespace() {
        *conteo.entry(palabra.to_lowercase()).or_default() += 1;
    }
    conteo
}

fn unir(total: &mut Conteo, parte: Conteo) {
    for (palabra, veces) in parte {
        *total.entry(palabra).or_default() += veces;
    }
}

fn main() {
    let textos = vec![
        String::from("el gato y el perro"),
        String::from("un gato duerme"),
        String::from("el perro ladra y el gato no"),
    ];
    let mut total = Conteo::new();
    for texto in &textos {
        let parte = contar(texto);
        unir(&mut total, parte);
    }
    let mut lista: Vec<_> = total.into_iter().collect();
    lista.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    for (palabra, veces) in lista.iter().take(3) {
        println!("{veces} {palabra}");
    }
}
```

```text
4 el
3 gato
2 perro
```

Antes de pensar en hilos, pregunta **quién posee qué** en cada función:

| Valor | Dueño | Quién lo usa | ¿Cómo? |
|---|---|---|---|
| `textos` | `main` | `contar` | Lo mira, `&str` |
| `parte` | `contar` lo crea y lo entrega | `unir` se lo queda | Movimiento |
| `total` | `main` | `unir` | Lo modifica, `&mut` |

Ahora la pregunta que abre el nivel 8: **¿qué filas se pueden hacer a la vez?**

* Contar cada texto, sí. Cada llamada mira un texto distinto y crea su propio conteo. Nadie estorba a nadie.
* Unir, no sin más. Todas las llamadas escriben en el mismo `total`, y un `&mut` es de uno en uno.

```text
 texto 1 ──► contar ──► parte 1 ──┐
 texto 2 ──► contar ──► parte 2 ──┼──► unir, unir, unir ──► total
 texto 3 ──► contar ──► parte 3 ──┘
   a la vez                            de uno en uno
```

Ese dibujo, partir, trabajar por separado y juntar, es la mitad de la programación paralela. Y fíjate: no has aprendido nada nuevo para hacerlo. Solo has leído las firmas. `&` significa «se puede compartir». `&mut` significa «hay que hacer cola».

## 2. Cierres: funciones que recuerdan

Un cierre es una función sin nombre que puede usar las variables de alrededor. Los hilos y las tareas reciben su trabajo en forma de cierre, así que los verás en cada página.

```rust
fn main() {
    let limite = 10;
    let pequenos: Vec<i32> = vec![4, 15, 8].into_iter().filter(|n| *n < limite).collect();
    println!("{pequenos:?}");

    let nombre = String::from("Ana");
    let saludar = move |hora: u8| format!("{nombre}, son las {hora}");
    println!("{}", saludar(9));
    println!("{}", saludar(10));
}
```

```text
[4, 8]
Ana, son las 9
Ana, son las 10
```

Por defecto, un cierre **toma prestado** lo que usa. Con `move`, **se lo queda**. Es necesario cuando el cierre puede vivir más que la función donde nació, y eso es justo lo que le pasa a un hilo.

| Trait | Se puede llamar | Porque |
|---|---|---|
| `Fn` | Muchas veces, incluso a la vez | Solo mira lo capturado |
| `FnMut` | Muchas veces, de una en una | Modifica lo capturado |
| `FnOnce` | Una vez | Consume lo capturado |

## 3. Compartir un dueño

`Rc` cuenta cuántos dueños tiene un valor y lo libera cuando se va el último. `RefCell` deja modificar a través de un `&` y comprueba la regla «muchos leen o uno escribe» mientras el programa funciona.

```rust
use std::cell::RefCell;
use std::rc::Rc;

fn main() {
    let registro = Rc::new(RefCell::new(Vec::new()));
    let otro = Rc::clone(&registro);
    otro.borrow_mut().push("entra Ana");
    registro.borrow_mut().push("entra Luis");
    println!(
        "{} dueños, {:?}",
        Rc::strong_count(&registro),
        registro.borrow()
    );
}
```

```text
2 dueños, ["entra Ana", "entra Luis"]
```

Recuerda la forma, porque en el nivel 8 cambiará una letra. `Rc` se convertirá en `Arc` y `RefCell` en `Mutex`. La idea es la misma, y sirve entre hilos.

## 4. Errores que suben

```rust
use anyhow::{Context, Result};

fn puerto(texto: &str) -> Result<u16> {
    let numero = texto
        .parse()
        .with_context(|| format!("«{texto}» no es un puerto"))?;
    Ok(numero)
}

fn main() {
    println!("{:?}", puerto("8080").ok());
    println!("{:#}", puerto("ochenta").unwrap_err());
}
```

```text
Some(8080)
«ochenta» no es un puerto: invalid digit found in string
```

`?` saca el valor si todo fue bien y, si no, sale de la función con el error. `with_context` añade qué se intentaba hacer. En una biblioteca usarás un enum de errores propio. En un programa, `anyhow` basta. En un servicio web, el nivel 10 te enseñará a convertirlos en respuestas.

## 5. Límites en los genéricos

`fn ordenar<T: Ord + Clone>(…)` acepta cualquier tipo que se pueda ordenar y clonar. En este tomo aparecen tres límites nuevos una y otra vez:

| Límite | Léelo así | Capítulo |
|---|---|---|
| `Send` | Se puede **entregar** a otro hilo | [8.2](../nivel-8/02.md) |
| `Sync` | Se puede **mirar** desde varios hilos | [8.2](../nivel-8/02.md) |
| `'static` | No depende de nada prestado que pueda desaparecer | [8.1](../nivel-8/01.md) |

`'static` engaña. No quiere decir que el valor viva para siempre. Quiere decir que **podría**, porque no lleva dentro préstamos de vida corta. Un `String` cumple `'static`. Un `&str` que apunta a ese `String`, no.

## Preparar el equipo

Necesitas Rust 1.95 o posterior. Este tomo se ha comprobado con Rust 1.101 y la edición 2024.

```powershell
rustup update stable
rustc --version
```

Cada nivel es un proyecto de Cargo con la forma de siempre: `src` para el proyecto final, `examples` para los programas de los capítulos y `tests` para las pruebas. Los niveles 9 y 10 descargan bibliotecas la primera vez, así que hazla con conexión.

## Taller de entrada

Escribe `mas_larga(textos: &[String]) -> Option<&str>`, que devuelva la palabra más larga entre todos los textos. A igualdad de longitud, la primera que aparezca. Después contesta: ¿qué parte se podría repartir entre varios hilos y qué habría que juntar al final?

<details>
<summary>Ver la solución razonada</summary>

```rust
fn mas_larga(textos: &[String]) -> Option<&str> {
    let mut mejor: Option<&str> = None;
    for palabra in textos.iter().flat_map(|t| t.split_whitespace()) {
        let gana = match mejor {
            Some(m) => palabra.chars().count() > m.chars().count(),
            None => true,
        };
        if gana {
            mejor = Some(palabra);
        }
    }
    mejor
}

fn main() {
    let textos = vec![
        String::from("un gato duerme"),
        String::from("el perro ladra mucho"),
    ];
    println!("{:?}", mas_larga(&textos));
    println!("{:?}", mas_larga(&[]));
}
```

```text
Some("duerme")
None
```

Cada hilo podría buscar la más larga de **su** texto. Al final se comparan las ganadoras, una por texto. La condición «la primera que aparezca» obliga a compararlas en el orden de los textos y no en el orden en que terminen los hilos. Guarda esa idea: al repartir trabajo, el orden de llegada deja de ser de fiar.

</details>

<details>
<summary>Respuestas de la prueba inicial</summary>

1. El cierre se queda con `nombre`. Usarlo después daría E0382.
2. `&T` es un préstamo: alguien más es el dueño y debe vivir más. `Rc<T>` es ser uno de los dueños.
3. Seguir con el `Vec` o salir devolviendo el error. Su función debe devolver un `Result` cuyo error se pueda construir desde `io::Error`.
4. Al cerrar la llave interior. Se imprime «dentro», «adiós b», «fuera» y «adiós a».
5. `sumar` tiene prestado `total` en exclusiva hasta su último uso, y `println!` lo lee en medio.
6. Que se pueda ordenar y clonar, y que no contenga préstamos de vida corta.

</details>

---

[Etapa 3](../README.md) · [Empezar el nivel 8](../nivel-8/README.md)
