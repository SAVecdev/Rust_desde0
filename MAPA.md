# Mapa editorial de Rust desde cero

[Libro](README.md) · [Índice del nivel 0](etapa-1/nivel-0/README.md)

Cada fila identifica el capítulo que enseña un tema por primera vez. La última columna delimita la ampliación pendiente. Las etapas 2 a 5 tienen índice y alcance previstos. La etapa 1 está completa: el capítulo de inicio y los niveles 0, 1, 2 y 3. [Índice del nivel 1](etapa-1/nivel-1/README.md). [Índice del nivel 2](etapa-1/nivel-2/README.md). [Índice del nivel 3](etapa-1/nivel-3/README.md). El próximo nivel será el 4, ya en la etapa 2.

## Inicio · Tu primer programa

| Referencia | Contenido desarrollado | Evidencia de aprendizaje | Ampliación reservada |
|---|---|---|---|
| [E1.Inicio](etapa-1/inicio/README.md) | Programa, compilador y ejecutable. Primera instalación, cargo new y cargo run, println!, comentarios y lectura de errores | Programa propio y siete ejercicios | N0, qué ocurre dentro del equipo. N1, entorno, rustc y Cargo en detalle |

## Nivel 0 · Fundamentos de computación

| Referencia | Contenido desarrollado | Evidencia de aprendizaje | Ampliación reservada |
|---|---|---|---|
| [E1.N0.01](etapa-1/nivel-0/01.md) | Abstracción y pedidos completos. Algoritmo, supuestos, entrada, estado, salida, variable, asignación, contrato e invariante. Máquinas cotidianas, contrato frente a algoritmo y condiciones de un algoritmo | Simulación con moneda y tabla | N2, enlaces y mutabilidad en Rust |
| [E1.N0.02](etapa-1/nivel-0/02.md) | CPU de papel, saltos y sección crítica. Hardware, software, dispositivos, CPU, registros, memoria, direcciones, caché, reloj. Tiempos de acceso y bucle en la CPU de papel | Traza de carga, resta y escritura | N3, pila y heap. N12, memoria virtual. N13, caché y medición |
| [E1.N0.03](etapa-1/nivel-0/03.md) | Acarreo, divisiones sucesivas y orden de bytes. Bits, bytes, bases, signo, rangos, desbordamiento, fracciones y unidades. Tarjetas binarias, tamaños de enteros y colores | Conversiones manuales | N2, operaciones y tipos numéricos de Rust |
| [E1.N0.04](etapa-1/nivel-0/04.md) | Codificación incorrecta e intervalos semiabiertos. ASCII, Unicode, UTF-8, grafemas, conversión decimal. Medidas de un texto en Rust, orden y normalización | Codificación de ñ y lectura de dígitos | N3, propiedad de cadenas. N5, procesamiento de texto |
| [E1.N0.05](etapa-1/nivel-0/05.md) | Ámbito, retorno y pila de llamadas. Lectura de main, compilación, ensamblador, interpretación, sistema operativo, procesos, hilos y errores. Etapas que detectan cada error, aislamiento de procesos y pila de tres funciones | Predicción de salidas | N1, herramientas. N8, sincronización |
| [E1.N0.06](etapa-1/nivel-0/06.md) | Bytes reales, cortes UTF-8 y TryParse. Terminal, PowerShell, rutas, lectura, conversión, escritura y persistencia. Órdenes básicas y registro de movimientos | Laboratorio libros.txt | N6, archivos desde Rust |
| [E1.N0.07](etapa-1/nivel-0/07.md) | Máximo, empates y leyes de De Morgan. Comparaciones, booleanos, tablas de verdad, pseudocódigo, selección, bucles, terminación y depuración. Orden de condiciones, valores límite, cuatro moldes de bucle y búsqueda binaria | Traza de credenciales | N2, implementación. N7, complejidad |
| [E1.N0.08](etapa-1/nivel-0/08.md) | Mutaciones y taller de taladros. Integración y casos límite. Aparcamiento con espera | Mostrador de préstamos y evaluación | N4, inventario con tipos propios. N5, biblioteca con búsquedas |
| [E1.N0.09](etapa-1/nivel-0/09.md) | Casos mínimos y comprobación de saldos. Resolución, selección por casos e inducción elemental. Mostrador ejecutable en PowerShell | Trazas, pruebas y clave razonada | N7, demostración de algoritmos |

## Nivel 1 · Introducción a Rust

| Referencia | Contenido desarrollado | Evidencia de aprendizaje | Ampliación reservada |
|---|---|---|---|
| [E1.N1.01](etapa-1/nivel-1/01.md) | Tipos estáticos, inferencia y seguridad de memoria. E0369, desbordamiento visible al construir y estrategias de memoria | Predicción de tres programas | N3, propiedad y préstamos |
| [E1.N1.02](etapa-1/nivel-1/02.md) | Rustup, toolchain, PATH y MSVC. Recorrido de una orden, PATH roto a propósito y documentación local | Inventario de herramientas | N12, destinos y enlace |
| [E1.N1.03](etapa-1/nivel-1/03.md) | rustc, archivos fuente y plantillas de impresión. Anchura, alineación, secuencias de escape y texto en crudo | Saludo en dos versiones | N2, expresiones |
| [E1.N1.04](etapa-1/nivel-1/04.md) | Paquetes, crates, manifiesto y bloqueo. Salida detallada, varios programas en src/bin y errores del manifiesto | Localizar el manifiesto | N6, dependencias y espacios de trabajo |
| [E1.N1.05](etapa-1/nivel-1/05.md) | VS Code, rust-analyzer, formato y Clippy. Atajos, renombrado y reparto de tareas entre herramientas | Editor frente al disco | N6, automatización |
| [E1.N1.06](etapa-1/nivel-1/06.md) | E0308, E0384 y E0382. E0425, E0061, avisos, anatomía de un diagnóstico y cuaderno de errores | Corrección de tres ejemplos | N2, mutabilidad. N3, movimientos |
| [E1.N1.07](etapa-1/nivel-1/07.md) | Comprobación, construcción y perfiles. Error que check no detecta y resta con distinto final según el perfil | Comparación de ejecutables | N13, medición de rendimiento |
| [E1.N1.08](etapa-1/nivel-1/08.md) | Git local, preparación, commits y remotos. Mensajes de commit y recuperación con git restore | Tres versiones de un archivo | N6, colaboración |
| [E1.N1.09](etapa-1/nivel-1/09.md) | Lectura, fin de entrada y ficha interactiva. Reparto de responsabilidades y marco con su prueba | Tres pruebas y casos de consola | N4, Result. N6, pruebas |
| [E1.N1.10](etapa-1/nivel-1/10.md) | Evaluación y soluciones con extensión de ciudad. Banco de práctica con tres encargos | Recibo y cuarto test | N2, tipos y control de flujo |

## Nivel 2 · Fundamentos de programación

| Referencia | Contenido desarrollado | Evidencia | Ampliación reservada |
|---|---|---|---|
| [E1.N2.01](etapa-1/nivel-2/01.md) | Variables, mutabilidad y constantes. Avisos de mut y de variable sin usar, E0381 y trazas | Programa turno y taller | N3, propiedad |
| [E1.N2.02](etapa-1/nivel-2/02.md) | Ámbitos, shadowing y bloques. Contador que no avanza y E0425 | Programa etiqueta y taller | N3, duración de préstamos |
| [E1.N2.03](etapa-1/nivel-2/03.md) | Enteros, límites y conversiones. Criterio para elegir tipo, desbordamiento según el perfil y riesgos de as | Programa enteros y taller | N13, representación y rendimiento |
| [E1.N2.04](etapa-1/nivel-2/04.md) | Decimales, booleanos, caracteres y texto. Dinero en céntimos, formato de números y clasificación de caracteres | Programa medidas y taller | N5, Unicode |
| [E1.N2.05](etapa-1/nivel-2/05.md) | Operadores, precedencia y cortocircuito. Usos del resto, porcentajes con enteros y condiciones con nombre | Programa reparto y taller | N7, análisis de algoritmos |
| [E1.N2.06](etapa-1/nivel-2/06.md) | Tuplas, arrays, índices y porciones. Tablas de dos dimensiones y accesos fuera de rango | Programa semana y taller | N3, slices |
| [E1.N2.07](etapa-1/nivel-2/07.md) | Funciones, parámetros y valores de retorno. Diseño en cuatro pasos y parámetros por copia | Programa cajas y taller | N4, Option |
| [E1.N2.08](etapa-1/nivel-2/08.md) | Decisiones con if, else if y match. Rangos, guardas, tablas de decisión, if let y retornos tempranos | Programa taquilla y taller | N4, patrones |
| [E1.N2.09](etapa-1/nivel-2/09.md) | Recorridos con for, rangos y acumuladores. Cuatro moldes de bucle y mostrador de la biblioteca en Rust | Programas registro y mostrador, y taller | N5, iteradores |
| [E1.N2.10](etapa-1/nivel-2/10.md) | Repeticiones con while, loop, break y continue. Elección del bucle, terminación y cifras de un número | Programa busqueda y taller | N7, búsquedas |
| [E1.N2.11](etapa-1/nivel-2/11.md) | Entrada, conversión y validación. Validación separada del teclado y varios datos por línea | Programa cantidad y taller | N4, errores |
| [E1.N2.12](etapa-1/nivel-2/12.md) | Recursividad y pila de llamadas. Traza sangrada, Euclides y coste de Fibonacci | Programa factorial y taller | N7, recursión y complejidad |
| [E1.N2.13](etapa-1/nivel-2/13.md) | Proyecto 1 · Calculadora de dos operandos. Módulo compartido y alcance de una prueba | Programa calculadora y taller | N4, Result |
| [E1.N2.14](etapa-1/nivel-2/14.md) | Proyecto 2 · Conversor de temperaturas. Tres clases de evidencia y tabla de valores | Programa conversor y taller | N6, pruebas |
| [E1.N2.15](etapa-1/nivel-2/15.md) | Proyecto 3 · Adivina el número. Azar aislado y comprobación de los cien secretos | Programa adivina y taller | N7, búsqueda binaria |
| [E1.N2.16](etapa-1/nivel-2/16.md) | Proyecto 4 · Simulador de cajero. Comprobar, calcular, guardar e invariante de saldo | Programa cajero y taller | N4, modelado de estado |
| [E1.N2.17](etapa-1/nivel-2/17.md) | Evaluación integradora y soluciones. Banco de tres encargos y lista de control | Sala, entradas y cuenta regresiva | N3, copia y movimiento |

## Nivel 3 · Propiedad y memoria

| Referencia | Contenido desarrollado | Evidencia | Ampliación reservada |
|---|---|---|---|
| [E1.N3.01](etapa-1/nivel-3/01.md) | Pila, montículo, marcos, punteros, longitud y capacidad. Textos fijos en el ejecutable | Medición de tamaños y dibujo de la memoria | N12, memoria virtual y asignadores |
| [E1.N3.02](etapa-1/nivel-3/02.md) | Tres reglas de propiedad, liberación al salir del ámbito y drop | Traza de vidas | N4, tipos propios. N8, propiedad compartida |
| [E1.N3.03](etapa-1/nivel-3/03.md) | Movimiento, tipos que se copian y clone. E0382 | Ficha entre dos manos | N4, derive de Copy y Clone |
| [E1.N3.04](etapa-1/nivel-3/04.md) | Referencias compartidas, desreferencia y parámetros prestados. E0596 y E0507 | Contador de vocales | N5, genéricos y traits |
| [E1.N3.05](etapa-1/nivel-3/05.md) | Referencias exclusivas, último uso, E0499, E0502 y E0506. Intercambio de valores | Corrección de un saldo | N8, mutabilidad interior y sincronización |
| [E1.N3.06](etapa-1/nivel-3/06.md) | Vec, crecimiento, tres recorridos y órdenes habituales | Lista de espera | N5, colecciones e iteradores |
| [E1.N3.07](etapa-1/nivel-3/07.md) | Rebanadas de listas y de texto, char_indices y cortes UTF-8 | Primera palabra sin copiar | N5, procesamiento de texto |
| [E1.N3.08](etapa-1/nivel-3/08.md) | Referencias colgantes, tiempos de vida en funciones, elisión y 'static | Elegir el texto más largo | N5, tiempos de vida en tipos |
| [E1.N3.09](etapa-1/nivel-3/09.md) | Método de cuatro preguntas y ocho errores, del E0382 al E0597 | Banco de ocho errores | N8, casos con varios hilos |
| [E1.N3.10](etapa-1/nivel-3/10.md) | Biblioteca con vistas del original y prueba de que no copia | Separador de palabras y cinco pruebas | N5, mapas. N6, archivos |
| [E1.N3.11](etapa-1/nivel-3/11.md) | Evaluación del nivel y cierre de la etapa | Registro de devoluciones con pruebas | N4, tipos propios |

## Criterio para seguir escribiendo

1. Buscar el término y sus equivalentes en el mapa. Si existe, formular qué habilidad nueva adquirirá el lector. Evitar copiar la explicación y el ejercicio originales.
2. Al abrir una etapa, incluir una prueba de entrada y recuperar en el propio tomo solo las definiciones, herramientas y ejemplos mínimos para resolverla. Ningún enlace a otra etapa debe ser obligatorio.
3. Marcar las menciones breves como recordatorios. Mantener una única explicación principal por concepto y enlazarla para quien quiera profundizar.
4. Antes de cerrar un capítulo, registrar aquí su alcance real, evidencia y frontera con los siguientes niveles. Revisar los enlaces y comprobar los ejemplos ejecutables.
5. Dar a cada capítulo el mismo recorrido: pregunta de partida, predicción, experimento, por qué y para qué, fallo provocado, repaso rápido y taller con solución razonada.
