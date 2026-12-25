# Fundamentos de computación
Etapa 1 · Nivel 0 | [Etapa](../README.md) · [Mapa](../../MAPA.md)

Imagina una biblioteca con una sola copia de un libro. Dos personas quieren llevárselo. ¿Qué debe recordar la computadora para que nadie prometa el mismo ejemplar dos veces? Usaremos esta pregunta para estudiar qué hace un programa, cómo se representa la información y cómo comprobar una solución antes de escribir Rust.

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
| ¿Cómo descubro qué errores se escapan de mis pruebas? | [Mutaciones y taller de taladros](08.md) · [Clave](09.md) |

## Cómo trabajar con el libro

Haz una pausa en cada predicción y escribe tu respuesta antes de continuar. Cuando una explicación muestre varios pasos, tapa el siguiente y calcula qué debería ocurrir. Conserva tus intentos para distinguir un error de cálculo de una regla que todavía no entiendes.

Puedes dividir la lectura en cuatro sesiones. En la primera, dibuja el recorrido de una petición (1 y 2). En la segunda, representa datos a mano (3 y 4). En la tercera, observa un programa y manipula archivos (5 y 6). En la última, diseña y prueba tu solución (7 y 8). Consulta el capítulo 9 después de intentarlo.

**Convenciones.** Los fragmentos con la etiqueta PowerShell se escriben en la terminal. El pseudocódigo y las instrucciones de la CPU son modelos para leer a mano. El ejemplo en Rust es una vista previa y no requiere instalación.
