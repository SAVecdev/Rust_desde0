# Fundamentos de computación

Etapa 1 · Nivel 0 | [Etapa](../README.md) · [Mapa](../../MAPA.md)

Ya has ejecutado tu primer programa. Este nivel levanta la tapa y mira qué ocurre debajo. Si todavía no lo has hecho, empieza por [Empieza aquí](../inicio/README.md).

Imagina una biblioteca con una sola copia de un libro. Dos personas quieren llevárselo. ¿Qué debe recordar la computadora para que nadie prometa el mismo ejemplar dos veces? Usaremos esta pregunta para estudiar qué hace un programa, cómo se representa la información y cómo comprobar una solución antes de escribirla en Rust.

**Prueba de entrada.** Si una pantalla muestra 0, ¿puedes saber si representa una cantidad, una respuesta negativa o un carácter? ¿Qué diferencia hay entre guardar un archivo y ejecutar un programa? Si todavía no lo sabes, estás en el lugar adecuado. Las respuestas aparecen en los capítulos 3 a 5.

## Índice

1. [Del problema a las instrucciones](01.md)
2. [Cómo trabaja la computadora](02.md)
3. [Bits, bytes y números](03.md)
4. [Cómo se guarda el texto](04.md)
5. [Del código fuente al proceso](05.md)
6. [Primer laboratorio de terminal](06.md)
7. [Lógica, decisiones y algoritmos](07.md)
8. [Proyecto y evaluación](08.md)
9. [Soluciones razonadas](09.md)

## Cómo está hecho cada capítulo

Todos siguen el mismo recorrido, para que descubras el porqué antes de memorizar nada:

1. **Pregunta de partida.** Una duda concreta que el capítulo resuelve.
2. **Predice.** Escribes qué crees que pasará.
3. **Compruébalo.** Haces el experimento, en papel o en la computadora.
4. **Por qué y para qué.** Qué problema resuelve la idea y qué precio tiene.
5. **Rómpelo a propósito.** Provocas el fallo para reconocerlo después.
6. **Repaso y taller.** Preguntas rápidas con respuesta y ejercicios con solución razonada en el [capítulo 9](09.md).

## Guía de práctica ampliada

Los capítulos incorporan experimentos con solución inmediata. Para aprovecharlos, cubre el resultado y anota primero tu predicción y el motivo. Si fallas, busca el primer paso que cambiarías.

| Pregunta que aprenderás a resolver | Práctica |
|---|---|
| ¿Qué información necesita una decisión? | [Pedidos completos y tarjetas de estado](01.md) |
| ¿Por qué pueden prometerse dos veces las mismas existencias? | [CPU de papel y dos mostradores](02.md) |
| ¿Qué ocurre cuando una suma deja de caber? | [Acarreo, signo y orden de bytes](03.md) |
| ¿Por qué se estropea una palabra al cortarla? | [Límites de UTF-8](04.md) |
| ¿Dónde continúa el programa al volver de una función? | [Pila de tarjetas](05.md) |
| ¿Cómo puedo comprobar los bytes y distinguir una entrada inválida? | [Laboratorios de PowerShell](06.md) |
| ¿Cómo justifico que mi algoritmo funciona para cualquier lista finita? | [Búsqueda del máximo y negación de reglas](07.md) |
| ¿Cómo acierto un número entre cien con siete preguntas? | [Juego de la búsqueda binaria](07.md) |
| ¿Por qué un cambio de una línea deja el programa colgado? | [Bucle en la CPU de papel](02.md) |
| ¿Cómo descubro qué errores se escapan de mis pruebas? | [Mutaciones y taller de taladros](08.md) · [Clave](09.md) |

## Cómo trabajar con el libro

Haz una pausa en cada predicción y escribe tu respuesta antes de continuar. Cuando una explicación muestre varios pasos, tapa el siguiente y calcula qué debería ocurrir. Conserva tus intentos para distinguir un error de cálculo de una regla que todavía no entiendes.

Dedica al menos una sesión a cada capítulo y dos al proyecto. Los capítulos 1 y 2 siguen una petición por dentro, el 3 y el 4 representan datos, el 5 y el 6 observan programas y archivos, y el 7 y el 8 te piden diseñar y probar tu propia solución. Consulta el capítulo 9 después de intentarlo.

**Convenciones.** Los fragmentos con la etiqueta PowerShell se escriben en la terminal. El pseudocódigo y las instrucciones de la CPU son modelos para leer a mano. Los ejemplos en Rust se pueden copiar en el proyecto `hola` que creaste en el capítulo de inicio. Si estás leyendo lejos de la computadora, el resultado siempre aparece impreso.

## Glosario del nivel

Consulta esta tabla cuando un término se te escape. La última columna dice dónde se explica con ejemplos.

| Término | En pocas palabras | Capítulo |
|---|---|---|
| Abstracción | Quedarse solo con los detalles que importan para un propósito | [1](01.md) |
| Algoritmo | Pasos precisos, posibles y que terminan | [1](01.md) |
| Ámbito | Zona del programa donde se puede usar un nombre | [5](05.md) |
| Argumento | Valor concreto que se entrega al llamar a una función | [5](05.md) |
| Asignación | Guardar un valor bajo un nombre | [1](01.md) |
| Bit | Dígito binario, 0 o 1 | [3](03.md) |
| Booleano | Valor que solo puede ser verdadero o falso | [7](07.md) |
| Búsqueda binaria | Descartar la mitad de los candidatos en cada paso | [7](07.md) |
| Byte | Ocho bits | [3](03.md) |
| Caché | Copia cercana de los datos que se usan ahora | [2](02.md) |
| Codificación | Acuerdo para representar caracteres con bytes | [4](04.md) |
| Contrato | Lo que se supone al entrar y lo que se garantiza al salir | [1](01.md) |
| Desbordamiento | Un resultado que no cabe en su tipo | [3](03.md) |
| Estado | Lo que el programa recuerda entre una petición y otra | [1](01.md) |
| Grafema | Lo que una persona percibe como una letra | [4](04.md) |
| Hilo | Secuencia de ejecución dentro de un proceso | [5](05.md) |
| Invariante | Propiedad que se conserva después de cada paso | [1](01.md) |
| Parámetro | Nombre con que una función recibe un valor | [5](05.md) |
| Pila de llamadas | Las funciones que esperan a que termine otra | [5](05.md) |
| Proceso | Un programa en marcha | [5](05.md) |
| Registro | Hueco mínimo y rapidísimo dentro del procesador | [2](02.md) |
| Ruta | Indicación de dónde está un archivo | [6](06.md) |
| Sección crítica | Parte que solo puede ejecutar uno a la vez | [2](02.md) |
| Traza | Registro de lo que ocurre en cada paso | [7](07.md) |
| UTF-8 | Codificación de Unicode de uno a cuatro bytes | [4](04.md) |
| Valor límite | Dato situado justo donde cambia una regla | [7](07.md) |

---

[Anterior · Empieza aquí](../inicio/README.md) · [Siguiente · Del problema a las instrucciones](01.md)
