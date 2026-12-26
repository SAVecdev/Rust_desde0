# Itinerario E · Compiladores y lenguajes

[Libro](../../../README.md) · [Etapa 5](../../README.md) · [Todos los itinerarios](../README.md) · [Empezar el capítulo E1](01.md)

Llevas todo el libro discutiendo con un compilador. Te ha señalado letras, ha deducido tipos que no escribiste y ha convertido tus bucles en instrucciones. Ahora vas a construir uno.

El lenguaje se llama **Nuez**. Cabe en la palma de la mano, y tiene lo que importa por dentro: variables, funciones, bucles, tipos que se deducen solos y errores que señalan el sitio. Al final escribirás un programa en Nuez y obtendrás un ejecutable de verdad.

```text
fun fib(n) {
    si n < 2 { n } sino { fib(n - 1) + fib(n - 2) }
}

fun principal() {
    escribe fib(35);
}
```

¿Y para qué, si no piensas inventar un lenguaje? Porque sus piezas están en todas partes: buscadores que entienden filtros, hojas de cálculo con fórmulas, archivos de configuración, plantillas, editores que subrayan errores. Quien ha escrito un compilador deja de tener miedo a cualquier texto con reglas.

## Qué necesitas saber al entrar

1. ¿Qué hace `match` con un `enum` que lleva datos dentro?
2. ¿Por qué un `enum` recursivo necesita `Box`?
3. ¿Qué diferencia hay entre `&str` y `String`?
4. ¿Qué hace `?` con un `Result`?

**Respuestas.** 1. Elige la rama y te entrega los datos de esa variante. 2. Porque sin él su tamaño sería infinito: `Box` guarda una dirección, que siempre mide lo mismo. 3. `&str` mira un texto de otro, `String` posee el suyo. 4. Si es `Ok` saca el valor, y si es `Err` sale de la función con él.

## Índice

- [E1. Tokens y gramática](01.md) · ¿Cómo se entiende un texto?
- [E2. Nombres y tipos](02.md) · ¿Qué significa cada nombre?
- [E3. Representación intermedia](03.md) · ¿Cómo simplifico el código?
- [E4. Generar código](04.md) · ¿Cómo llega a la máquina?
- [E5. Proyecto · Un lenguaje pequeño](05.md) · ¿Puedo defender mis decisiones?

## El camino completo

| Paso | Entra | Sale | Archivo | Capítulo |
|---|---|---|---|---|
| Léxico | Texto | Piezas sueltas | `lexico.rs` | E1 |
| Sintaxis | Piezas | Un árbol | `sintaxis.rs` | E1 |
| Tipos | El árbol | Lo mismo, comprobado | `tipos.rs` | E2 |
| Representación | El árbol | Pasos sencillos | `ri.rs` | E3 |
| Optimización | Pasos | Menos pasos | `optimiza.rs` | E3 |
| Máquina virtual | Pasos | El resultado | `maquina.rs` | E4 |
| Código nativo | Pasos | Instrucciones del procesador | `nativo.rs` | E4 |

## Preparar el taller

```powershell
Set-Location X:\rust\etapa-5\nivel-15\e-compiladores
$destino = Join-Path $HOME ("rust-15e-" + [guid]::NewGuid().ToString())
New-Item -ItemType Directory -Path $destino
Copy-Item -Path nuez -Destination $destino -Recurse
Set-Location -LiteralPath (Join-Path $destino "nuez")
cargo run --quiet --release -- ejecutar programas\primos.nz
```

La primera vez tarda un par de minutos, porque descarga y compila **Cranelift**, la biblioteca que genera instrucciones. No hace falta instalar nada más.

## Glosario del itinerario

| Término | En pocas palabras | Capítulo |
|---|---|---|
| Pieza, o *token* | Una palabra, un número o un signo | [E1](01.md) |
| Gramática | Las reglas de cómo se juntan las piezas | [E1](01.md) |
| Árbol sintáctico, o AST | El programa sin espacios ni paréntesis, con su forma | [E1](01.md) |
| Precedencia | Qué operador agarra más fuerte | [E1](01.md) |
| Ámbito | La zona del programa en la que existe un nombre | [E2](02.md) |
| Inferencia | Deducir tipos que nadie ha escrito | [E2](02.md) |
| Unificar | Declarar que dos tipos son el mismo | [E2](02.md) |
| Representación intermedia | Un idioma entre el humano y el procesador | [E3](03.md) |
| SSA | Forma en la que cada valor se define una sola vez | [E3](03.md) |
| Pasada | Un recorrido que mejora el código en una sola cosa | [E3](03.md) |
| Máquina virtual | Un programa que imita a un procesador sencillo | [E4](04.md) |
| JIT | Traducir a instrucciones y ejecutarlas al momento | [E4](04.md) |
| Enlazar | Juntar trozos ya traducidos en un solo ejecutable | [E4](04.md) |

## Para seguir

* *Crafting Interpreters*, de Robert Nystrom. Es gratuito en la web y es el mejor libro para continuar.
* La guía para desarrolladores del compilador de Rust, `rustc-dev-guide`. Verás que reconoces casi todo.
* La documentación de Cranelift, y la del proyecto Wasmtime, que lo usa.
* Bibliotecas que ahorran partes: `logos` para las piezas, `chumsky` o `winnow` para el árbol, `ariadne` para dibujar errores.

---

[Todos los itinerarios](../README.md) · [Empezar el capítulo E1](01.md)
