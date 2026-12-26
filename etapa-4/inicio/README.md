# Repaso de entrada a la etapa 4

[Libro](../../README.md) · [Etapa 4](../README.md) · [Mapa](../../MAPA.md)

> **Pregunta de partida.** ¿Tengo lo necesario para abrir las piezas del lenguaje?
>
> **Al terminar podrás** modificar una biblioteca pequeña sabiendo qué promete a quien la usa, dónde están sus datos y qué prueba vigila cada promesa.

Este tomo se puede leer sin los anteriores si ya escribes Rust con cierta soltura. Si vienes de la etapa 3, haz la prueba y sigue adelante. Si hace tiempo que no programas, dedica una tarde a este capítulo: todo gira alrededor de una biblioteca de unas treinta líneas.

## La prueba

Contesta en papel. Las respuestas están al final.

**1.** ¿Qué imprime?

```rust
use std::rc::Rc;

fn main() {
    let a = Rc::new(String::from("hola"));
    let b = Rc::clone(&a);
    println!("{} {}", Rc::strong_count(&a), a.len() + b.len());
    drop(a);
    println!("{}", Rc::strong_count(&b));
}
```

**2.** ¿Qué puede hacer con `x` una función `fn f<T: Clone>(x: &T)`, y qué no?

**3.** ¿Por qué no compila?

```rust
fn mayor(a: &str, b: &str) -> &str {
    if a.len() >= b.len() { a } else { b }
}

fn main() {
    println!("{}", mayor("sol", "luna"));
}
```

```text
error[E0106]: missing lifetime specifier
 --> examples\prueba.rs:1:31
  |
1 | fn mayor(a: &str, b: &str) -> &str {
  |             ----     ----     ^ expected named lifetime parameter
  |
  = help: this function's return type contains a borrowed value, but the signature does not say whether it is borrowed from `a` or `b`
help: consider introducing a named lifetime parameter
  |
1 | fn mayor<'a>(a: &'a str, b: &'a str) -> &'a str {
  |         ++++     ++          ++          ++
```

**4.** Un `Vec<u8>` con capacidad para 100 y longitud 3. ¿Cuántos bytes ocupa la variable y cuántos hay reservados aparte, en un equipo de 64 bits?

**5.** ¿Qué diferencia hay entre una prueba dentro de `src` y otra en la carpeta `tests`?

**6.** ¿Cuándo debe una función devolver `Result` y cuándo entrar en pánico?

| Aciertos | Qué hacer |
|---|---|
| 5 o 6 | Empieza el [nivel 11](../nivel-11/README.md) |
| 3 o 4 | Lee abajo los apartados de los fallos |
| Menos de 3 | Lee este capítulo entero con el teclado delante. Si cuesta, las etapas 2 y 3 desarrollan cada idea con calma |

## 1. Una biblioteca mínima

Una **pila** con un máximo de elementos. Sirve para «deshacer»: recuerda los últimos cambios y no crece sin fin.

```powershell
New-Item -ItemType Directory -Force "$HOME\practicas" | Out-Null
Set-Location "$HOME\practicas"
cargo new --lib pila
Set-Location pila
```

Sustituye el contenido de `src\lib.rs` por esto. El `main` del final está solo para que veas lo que hace. No lo copies en tu biblioteca, porque allí nadie lo llamaría:

```rust
use std::fmt;

/// Una pila que guarda como mucho `maximo` elementos.
#[derive(Debug, Clone)]
pub struct Pila<T> {
    datos: Vec<T>,
    maximo: usize,
}

/// La pila está llena. Devuelve el elemento que no ha cabido.
#[derive(Debug, PartialEq, Eq)]
pub struct Llena<T>(pub T);

impl<T> fmt::Display for Llena<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("la pila está llena")
    }
}

impl<T: fmt::Debug> std::error::Error for Llena<T> {}

impl<T> Pila<T> {
    /// # Panics
    ///
    /// Si `maximo` es cero.
    pub fn new(maximo: usize) -> Self {
        assert!(maximo > 0, "una pila necesita sitio");
        Self {
            datos: Vec::with_capacity(maximo),
            maximo,
        }
    }

    pub fn meter(&mut self, valor: T) -> Result<(), Llena<T>> {
        if self.datos.len() == self.maximo {
            return Err(Llena(valor));
        }
        self.datos.push(valor);
        Ok(())
    }

    pub fn sacar(&mut self) -> Option<T> {
        self.datos.pop()
    }

    pub fn cima(&self) -> Option<&T> {
        self.datos.last()
    }
}

fn main() {
    let mut p = Pila::new(2);
    println!("{:?} {:?} {:?}", p.meter("a"), p.meter("b"), p.meter("c"));
    println!("{:?}", p.cima());
    println!("{:?} {:?}", p.sacar(), p.cima());
}
```

```text
Ok(()) Ok(()) Err(Llena("c"))
Some("b")
Some("b") Some("a")
```

Son pocas líneas y contienen cinco decisiones. Este tomo va de tomarlas con conocimiento:

| Decisión | Por qué |
|---|---|
| Los campos son privados | Nadie de fuera puede dejar más elementos que el máximo |
| `meter` devuelve lo que no ha cabido | Si no, el valor se perdería al fallar |
| `new` entra en pánico con cero | Es un error de quien programa, no de quien usa el programa |
| `cima` presta y `sacar` entrega | El nombre y el tipo dicen quién se queda el dato |
| No hay ninguna condición sobre `T` | Vale para cualquier tipo, incluso los que no se pueden copiar |

A los campos privados se debe algo importante, el **invariante**: una frase que siempre es verdad, aquí «nunca hay más de `maximo`». Se comprueba en un sitio, `meter`, y todo lo demás puede confiar. En el nivel 11, la seguridad entera del código `unsafe` descansa en invariantes así.

## 2. Contratos de tipos

Una firma es un contrato con dos partes. Lo que **pide** y lo que **promete**.

### Genéricos y traits

`T` significa «cualquier tipo, y no sé nada de él». Con un valor de tipo `T` solo puedes moverlo, prestarlo y soltarlo. Para hacer algo más hay que pedirlo:

```rust
fn repetido<T: PartialEq>(datos: &[T]) -> Option<&T> {
    datos
        .iter()
        .enumerate()
        .find(|(i, x)| datos[..*i].contains(x))
        .map(|(_, x)| x)
}

fn main() {
    println!("{:?} {:?}", repetido(&[3, 1, 3]), repetido(&["a", "b"]));
}
```

```text
Some(3) None
```

`T: PartialEq` es la condición. Quien llama debe cumplirla y quien escribe la función puede usarla. **Pide lo mínimo.** Cada condición de más deja fuera tipos que habrían servido.

El compilador crea una copia de la función por cada tipo usado. A eso se le llama *monomorfización*: rápido al ejecutar, más lento de compilar y más código. La alternativa es `&dyn Trait`, una sola función que busca el método en una tabla mientras se ejecuta. Permite mezclar tipos distintos en una lista.

| | `T: Trait` | `dyn Trait` |
|---|---|---|
| ¿Cuándo se elige? | Al compilar | Al ejecutar |
| ¿Tipos mezclados en un `Vec`? | No | Sí, con `Box<dyn Trait>` |
| ¿Se puede integrar en quien llama? | Sí | Casi nunca |

### Tiempos de vida

La pregunta 3. La función devuelve un texto prestado, ¿de `a` o de `b`? Depende de los datos. El compilador necesita saberlo sin ejecutar, porque de ello depende hasta cuándo es válido el resultado. Se dice así:

```rust
fn mayor<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() { a } else { b }
}

fn main() {
    println!("{}", mayor("sol", "luna"));
}
```

```text
luna
```

`'a` no alarga la vida de nada. **Describe** una relación: «el resultado vale mientras valgan los dos». Si solo hay un argumento prestado, como en `cima(&self) -> Option<&T>`, no hace falta escribirlo: solo puede salir de ahí.

## 3. Dónde están los datos

```text
 variable p (en la pila de llamadas)          montón
┌───────────┬──────────┬──────────┬────────┐   ┌───┬───┐
│ dirección │ capacidad│ longitud │ maximo │   │ a │ b │
└─────┬─────┴──────────┴──────────┴────────┘   └───┴───┘
      └────────────────────────────────────────►
```

La variable ocupa cuatro palabras, siempre las mismas. Los elementos están en otro sitio, el **montón**, que se pide y se devuelve. Al salir `p` de ámbito, `Vec` lo libera. Nadie tiene que acordarse.

```rust
use std::mem::size_of;
use std::rc::Rc;

fn main() {
    println!("Vec<u8>       {}", size_of::<Vec<u8>>());
    println!("String        {}", size_of::<String>());
    println!("&str          {}", size_of::<&str>());
    println!("Box<u64>      {}", size_of::<Box<u64>>());
    println!("Option<Box>   {}", size_of::<Option<Box<u64>>>());
    println!("Rc<String>    {}", size_of::<Rc<String>>());
}
```

```text
Vec<u8>       24
String        24
&str          16
Box<u64>      8
Option<Box>   8
Rc<String>    8
```

Fíjate en la quinta línea. `Option` no ocupa nada más, porque un `Box` nunca vale cero y ese hueco se usa para `None`. En el nivel 11 aprenderás a decírselo tú al compilador.

Cuándo se usa cada dueño:

| Tipo | Cuándo |
|---|---|
| `T` a secas | Lo normal |
| `Box<T>` | Un dueño, y el dato en el montón: tipos recursivos, `dyn Trait` |
| `Rc<T>` | Varios dueños, un solo hilo |
| `Arc<T>` | Varios dueños entre hilos |
| `RefCell<T>` | Modificar a través de `&`, comprobando la regla al ejecutar |
| `Mutex<T>` | Lo mismo, entre hilos |

### Mover y soltar

Al mover, se copian esas pocas palabras y la variable antigua queda inutilizable. No se copian los elementos. Y `Drop` permite hacer algo al final de la vida:

```rust
struct Aviso(&'static str);

impl Drop for Aviso {
    fn drop(&mut self) {
        println!("suelto {}", self.0);
    }
}

fn main() {
    let _a = Aviso("a");
    let b = Aviso("b");
    drop(b);
    let _c = Aviso("c");
    println!("fin");
}
```

```text
suelto b
fin
suelto c
suelto a
```

Las que quedan se sueltan en orden **inverso** al de creación, porque la última puede estar usando a las anteriores. Archivos, cerrojos y memoria se liberan así en todo el lenguaje.

## 4. Errores: `Result` o pánico

| Situación | Usa |
|---|---|
| Puede pasar con el programa bien escrito: disco lleno, texto mal escrito | `Result` |
| Puede faltar y es normal | `Option` |
| Solo puede pasar si hay un error de programación | Pánico, documentado en `# Panics` |

`Llena<T>` implementa `Error`. Gracias a eso funciona con `?` en una función que devuelva `Box<dyn Error>`, junto a errores de otro tipo.

## 5. Pruebas que vigilan promesas

Cada promesa de la documentación merece una prueba. Añade al final de `src\lib.rs`:

```rust,ignore
#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn al_llenarse_devuelve_el_valor() {
        let mut p = Pila::new(1);
        assert_eq!(p.meter(String::from("a")), Ok(()));
        assert_eq!(p.meter(String::from("b")), Err(Llena("b".into())));
        assert_eq!(p.sacar().as_deref(), Some("a"));
    }

    #[test]
    #[should_panic(expected = "necesita sitio")]
    fn sin_sitio_no_hay_pila() {
        Pila::<u8>::new(0);
    }
}
```

| Dónde | Qué ve | Para qué |
|---|---|---|
| `src`, con `#[cfg(test)]` | Todo, incluso lo privado | Detalles internos |
| `tests` | Solo lo público, como cualquier usuario | El contrato |
| Ejemplos en `///` | Solo lo público | Que la documentación no mienta |

```powershell
cargo test
cargo clippy
```

### Un proyecto con varias partes

Los niveles de este tomo son *workspaces*: varios crates que comparten `Cargo.lock` y carpeta `target`.

```text
nivel-11
├─ Cargo.toml        [workspace] members = [ … ]
├─ taller            los ejemplos de los capítulos
└─ …                 los crates del proyecto final
```

| Quieres | Escribe |
|---|---|
| Ejecutar un ejemplo del taller | `cargo run -q -p taller --example nombre` |
| Probar solo un crate | `cargo test -p nombre` |
| Probarlo todo | `cargo test --workspace` |

## Fallo provocado

En `Pila`, haz público el campo `datos` y escribe en una función de prueba `p.datos.push(9)` con la pila llena. Compila, funciona, y `p` tiene tres elementos con un máximo de dos.

`meter` ya no los rechazará nunca, porque compara con `==` y la longitud se ha saltado el valor. **Un invariante que cualquiera puede romper no es un invariante.** Con `>=` el daño sería menor. Con el campo privado, imposible.

## Taller de entrada

Añade a `Pila`:

1. `iter`, que recorre de la cima al fondo sin sacar nada.
2. `meter_olvidando`, que si está llena tira el elemento **más antiguo** y lo devuelve.
3. Una prueba de cada una.

<details>
<summary>Ver la solución razonada</summary>

```rust,ignore
impl<T> Pila<T> {
    /// De la cima al fondo.
    pub fn iter(&self) -> impl Iterator<Item = &T> {
        self.datos.iter().rev()
    }

    /// Mete siempre. Si no cabe, devuelve el más antiguo.
    pub fn meter_olvidando(&mut self, valor: T) -> Option<T> {
        let olvidado = (self.datos.len() == self.maximo).then(|| self.datos.remove(0));
        self.datos.push(valor);
        olvidado
    }
}

#[test]
fn recorre_y_olvida() {
    let mut p = Pila::new(2);
    assert_eq!(p.meter_olvidando(1), None);
    assert_eq!(p.meter_olvidando(2), None);
    assert_eq!(p.meter_olvidando(3), Some(1));
    assert_eq!(p.iter().collect::<Vec<_>>(), [&3, &2]);
}
```

`impl Iterator` promete «algo que se recorre» sin decir qué, y así puedes cambiarlo sin romper a nadie.

`remove(0)` desplaza todos los demás. Con veinte elementos da igual. Con un millón, cada llamada mueve un millón. `VecDeque` lo haría sin mover nada. ¿Cuándo compensa cambiarlo? Se decide **midiendo**, y eso es el nivel 13. Lo bueno es que, con el campo privado, nadie se enteraría del cambio.

</details>

<details>
<summary>Respuestas de la prueba inicial</summary>

1. `2 8` y después `1`. Clonar un `Rc` añade un dueño, no copia el texto.
2. Clonarlo y pasarlo prestado a otras. No puede compararlo, imprimirlo ni modificarlo, porque no lo ha pedido.
3. Falta decir de cuál de los dos argumentos sale el préstamo.
4. 24 bytes la variable: dirección, capacidad y longitud. Aparte, 100 bytes reservados, de los que 3 están en uso.
5. La de `src` ve lo privado. La de `tests` usa la biblioteca desde fuera.
6. `Result` si puede ocurrir con el programa bien escrito. Pánico si delata un error de programación.

</details>

---

[Etapa 4](../README.md) · [Empezar el nivel 11](../nivel-11/README.md)
