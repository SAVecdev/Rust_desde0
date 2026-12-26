# Itinerario G · Seguridad y criptografía

[Libro](../../../README.md) · [Etapa 5](../../README.md) · [Todos los itinerarios](../README.md) · [Empezar el capítulo G1](01.md)

Un cerrajero sabe abrir puertas. Es la única manera de fabricar buenas cerraduras. Lo que lo distingue de un ladrón no son las herramientas, sino **de quién es la puerta** y quién le ha llamado.

En este itinerario aprenderás a mirar un programa con ojos de quien quiere romperlo, a encontrar fallos con herramientas que trabajan solas, a usar cifrado sin inventarlo y a encerrar lo que no es de fiar. Todo, sobre programas de este libro y en tu propio equipo. Al final auditarás una aplicación con ocho agujeros y la arreglarás.

> **La regla del itinerario.** Solo se prueba lo que es tuyo, o aquello para lo que tienes un permiso **por escrito** que dice qué, cuándo y hasta dónde. «Solo estaba mirando» no es una defensa: en la mayoría de países, entrar sin permiso es delito aunque no rompas nada. El capítulo G1 empieza por ahí.

## Qué necesitas saber al entrar

1. ¿Qué cinco cosas permite un bloque `unsafe`?
2. ¿Qué diferencia hay entre un `panic!` y un `Result`?
3. ¿Qué garantiza Rust sobre la memoria, y qué **no** garantiza sobre la lógica?
4. ¿Qué es una prueba de propiedades?

**Respuestas.** 1. Seguir punteros crudos, llamar a funciones `unsafe`, usar estáticos mutables, implementar traits `unsafe` y leer uniones. 2. El pánico corta el hilo, y el `Result` lo decide quien llama. 3. Que no accedes a memoria ajena ni liberada. No sabe si has olvidado comprobar un permiso. 4. Una regla que se comprueba con muchos datos inventados.

La tercera es el corazón de todo. Rust elimina una familia entera de agujeros, la más dañina de la historia. Los ocho del capítulo G5 están escritos en Rust **sin un solo `unsafe`**.

## Índice

- [G1. Pensar como atacante](01.md) · ¿Qué puede salir mal?
- [G2. Fuzzing y Miri](02.md) · ¿Cómo encuentro fallos que no imagino?
- [G3. Criptografía aplicada](03.md) · ¿Cómo protejo datos sin inventar cifrado?
- [G4. Aislar procesos](04.md) · ¿Y si el atacante ya está dentro?
- [G5. Proyecto · Auditoría](05.md) · ¿Puedo defender mis decisiones?

## Preparar el taller

```powershell
Set-Location X:\rust\etapa-5\nivel-15\g-seguridad
$destino = Join-Path $HOME ("rust-15g-" + [guid]::NewGuid().ToString())
New-Item -ItemType Directory -Path $destino
Copy-Item -Path superficie,para-revisar,mensajes,cofre,encierro,laboratorio -Destination $destino -Recurse
Set-Location -LiteralPath (Join-Path $destino "superficie")
cargo test
```

| Carpeta | Qué es | Capítulo |
|---|---|---|
| `superficie` | Señala dónde empezar a mirar en un paquete | G1 |
| `para-revisar` | Un paquete con problemas, para practicar | G1 |
| `mensajes` | Un lector de datos roto y otro sano, con pruebas y fuzzing | G2 |
| `cofre` | Cifra con contraseña y firma archivos | G3 |
| `encierro` | Un proceso de confianza y otro encerrado | G4 |
| `laboratorio` | Una aplicación vulnerable y su versión corregida | G5 |

Para el fuzzing del capítulo G2 hacen falta el Rust *nightly* y Linux. En Windows, lo más cómodo es WSL2, que se explica en la etapa 4. El resto funciona en Windows, macOS y Linux.

> Todo se ha ejecutado en Linux. La parte del capítulo G4 que es propia de Windows solo se ha comprobado que **compila**.

## Glosario del itinerario

| Término | En pocas palabras | Capítulo |
|---|---|---|
| Alcance | Lo que tienes permiso para probar | [G1](01.md) |
| Superficie de ataque | Todos los sitios por los que entra algo de fuera | [G1](01.md) |
| Frontera de confianza | La línea donde un dato deja de ser de fiar | [G1](01.md) |
| Fuzzing | Probar millones de datos extraños, guiándose por lo que descubren | [G2](02.md) |
| Oráculo | Lo que decide si una prueba ha ido mal | [G2](02.md) |
| Cifrado autenticado | Esconde el contenido **y** descubre si lo han tocado | [G3](03.md) |
| Nonce | Un número que se usa una sola vez | [G3](03.md) |
| Sal | Azar que hace distintas dos claves iguales | [G3](03.md) |
| Mínimo privilegio | Tener solo los permisos que hacen falta | [G4](04.md) |
| Autorización | Comprobar que **esta** persona puede hacer **esto** | [G5](05.md) |

## Para seguir

* *Rust Fuzz Book*, sobre `cargo-fuzz`.
* *Crypto 101*, gratuito, para entender las piezas del capítulo G3.
* Las guías de OWASP (*Cheat Sheet Series*), cortas y prácticas.
* La base de avisos RustSec y su herramienta `cargo audit`.
* Plataformas legales para practicar, como PortSwigger Web Security Academy o picoCTF.

---

[Todos los itinerarios](../README.md) · [Empezar el capítulo G1](01.md)
