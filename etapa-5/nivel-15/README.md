# Nivel 15 · Ocho itinerarios

[Libro](../../README.md) · [Etapa 5](../README.md) · [Repaso de entrada](../inicio/README.md) · [Mapa](../../MAPA.md)

Ocho especialidades independientes. Entra por la que quieras. Cada una tiene cinco capítulos, sus propias preguntas de entrada, su glosario y sus programas.

## A · Motores de bases de datos

¿Qué hace una base de datos cuando se va la luz a mitad de una frase? Construirás páginas, un árbol B, un diario de recuperación y un planificador de consultas, y los juntarás en una base de datos que sobrevive a cortes en cualquier byte.

[Entrar](a-bases-de-datos/README.md) · [A1](a-bases-de-datos/01.md) · [A2](a-bases-de-datos/02.md) · [A3](a-bases-de-datos/03.md) · [A4](a-bases-de-datos/04.md) · [A5 · Proyecto](a-bases-de-datos/05.md)

## B · Sistemas embebidos

Un ordenador del tamaño de una uña, sin sistema operativo. Encenderás una luz escribiendo en una dirección, hablarás con un sensor, atenderás interrupciones y programarás una estación que ahorra batería.

[Entrar](b-embebidos/README.md) · [B1](b-embebidos/01.md) · [B2](b-embebidos/02.md) · [B3](b-embebidos/03.md) · [B4](b-embebidos/04.md) · [B5 · Proyecto](b-embebidos/05.md)

## C · WebAssembly y web

Rust dentro del navegador. Verás qué ejecuta de verdad, cuánto cuesta cruzar a JavaScript, cómo se actualiza una pantalla y cómo cargar complementos ajenos sin que hagan daño.

[Entrar](c-webassembly/README.md) · [C1](c-webassembly/01.md) · [C2](c-webassembly/02.md) · [C3](c-webassembly/03.md) · [C4](c-webassembly/04.md) · [C5 · Proyecto](c-webassembly/05.md)

## D · Núcleos y Linux

La primera instrucción que ejecuta un procesador al encenderse será tuya. Memoria virtual, procesos, una consola. Después, un módulo dentro de Linux y un programa que lo observa.

[Entrar](d-nucleos/README.md) · [D1](d-nucleos/01.md) · [D2](d-nucleos/02.md) · [D3](d-nucleos/03.md) · [D4](d-nucleos/04.md) · [D5 · Proyecto](d-nucleos/05.md)

## E · Compiladores y lenguajes

Inventarás un lenguaje y lo llevarás desde el texto hasta un ejecutable. Con inferencia de tipos, optimizaciones y cuatrocientos programas al azar comprobando que no te equivocas.

[Entrar](e-compiladores/README.md) · [E1](e-compiladores/01.md) · [E2](e-compiladores/02.md) · [E3](e-compiladores/03.md) · [E4](e-compiladores/04.md) · [E5 · Proyecto](e-compiladores/05.md)

## F · Videojuegos y gráficos

Un motor pequeño hecho a mano, un efecto de agua en la tarjeta gráfica y un juego completo con Bevy, que un robot juega solo para probarlo.

[Entrar](f-videojuegos/README.md) · [F1](f-videojuegos/01.md) · [F2](f-videojuegos/02.md) · [F3](f-videojuegos/03.md) · [F4](f-videojuegos/04.md) · [F5 · Proyecto](f-videojuegos/05.md)

## G · Seguridad y criptografía

Pensar como quien ataca para defender mejor. Siempre sobre programas tuyos: romper un lector de datos con una máquina que explora sola, cifrar archivos, encerrar procesos y auditar una aplicación con ocho agujeros.

[Entrar](g-seguridad/README.md) · [G1](g-seguridad/01.md) · [G2](g-seguridad/02.md) · [G3](g-seguridad/03.md) · [G4](g-seguridad/04.md) · [G5 · Proyecto](g-seguridad/05.md)

## H · Datos e inteligencia artificial

Setecientos cincuenta mil viajes en bici. Los explorarás, acelerarás Python con Rust, harás una red de neuronas sin bibliotecas y publicarás un servicio que predice y admite cuándo no sabe.

[Entrar](h-datos-ia/README.md) · [H1](h-datos-ia/01.md) · [H2](h-datos-ia/02.md) · [H3](h-datos-ia/03.md) · [H4](h-datos-ia/04.md) · [H5 · Proyecto](h-datos-ia/05.md)

## Cómo estudiar un itinerario

1. **Contesta sus preguntas de entrada.** Están en su primera página, con respuestas.
2. **Copia los programas fuera del libro**, con las órdenes que da. Así puedes romperlos sin miedo.
3. **Predice, ejecuta, compara.** La predicción equivocada es la que enseña.
4. **Haz el fallo provocado.** En esta etapa casi todos rompen algo que *parece* seguir funcionando.
5. **No te saltes el proyecto propio.** El quinto capítulo enseña uno hecho. El tuyo es el que cuenta.

Un ritmo razonable es un capítulo por semana y tres o cuatro semanas para el proyecto. Dos meses por itinerario. Es mejor terminar uno que empezar cuatro.

## Seis ideas que aparecen en los ocho

Si haces dos itinerarios verás que se parecen más de lo que prometían sus nombres:

| Idea | Dónde la verás |
|---|---|
| Dos implementaciones que deben coincidir | El árbol B contra `BTreeMap`, el intérprete contra el código nativo, Rust contra Python |
| Azar con semilla, para poder repetir un fallo | Las pruebas de A, E, F y H |
| La parte que decide no sabe cómo se muestra ni quién pregunta | Las reglas del juego, el dominio del editor, el modelo del servicio |
| Los datos de fuera se comprueban en la frontera, una vez | La página del disco, la llamada al sistema, el mensaje, la petición |
| Lo que se escribe, se escribe sin destruir lo anterior | El diario de A, el archivo provisional de G |
| Una prueba que nunca has visto fallar no demuestra nada | Todos los fallos provocados |

Son ideas de **ingeniería**, no de Rust. Te servirán cuando el lenguaje sea otro.

## El final del libro

Empezaste con una moneda y un vaso de papel que hacían de memoria. Si has llegado hasta aquí, has escrito algo que arranca, que guarda, que dibuja o que aprende.

No queda un nivel 16, y es a propósito. A partir de aquí nadie ha escrito el capítulo siguiente. Tres maneras de seguir:

* **Contribuye a algo que uses.** Empieza por una explicación mal escrita o un caso que falla. Leer código ajeno con un propósito enseña más que cualquier libro.
* **Mantén algo tuyo un año.** El segundo mes de un proyecto enseña lo que el primero no puede: qué decisiones molestan.
* **Explícaselo a alguien.** Descubrirás qué no habías entendido.

Y vuelve a la primera página de vez en cuando. Lo que entonces era difícil te dirá lo lejos que has llegado.

---

[Etapa 5](../README.md) · [Mapa](../../MAPA.md)
