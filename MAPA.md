# Mapa editorial de Rust desde cero

[Libro](README.md) · [Índice del nivel 0](etapa-1/nivel-0/README.md)

Cada fila identifica el capítulo que enseña un tema por primera vez. La última columna delimita la ampliación pendiente. La etapa 1 está completa: el capítulo de inicio y los niveles 0, 1, 2 y 3. La etapa 2 está completa: el repaso de entrada y los niveles 4, 5, 6 y 7. La etapa 3 está completa: el repaso de entrada y los niveles 8, 9 y 10. La etapa 4 está completa: el repaso de entrada y los niveles 11, 12, 13 y 14. La etapa 5 está completa: el repaso de entrada y los ocho itinerarios del nivel 15. [Índice del nivel 1](etapa-1/nivel-1/README.md). [Índice del nivel 2](etapa-1/nivel-2/README.md). [Índice del nivel 3](etapa-1/nivel-3/README.md). [Índice del nivel 4](etapa-2/nivel-4/README.md). [Índice del nivel 5](etapa-2/nivel-5/README.md). [Índice del nivel 6](etapa-2/nivel-6/README.md). [Índice del nivel 7](etapa-2/nivel-7/README.md). [Índice del nivel 8](etapa-3/nivel-8/README.md). [Índice del nivel 9](etapa-3/nivel-9/README.md). [Índice del nivel 10](etapa-3/nivel-10/README.md). [Índice del nivel 11](etapa-4/nivel-11/README.md). [Índice del nivel 12](etapa-4/nivel-12/README.md). [Índice del nivel 13](etapa-4/nivel-13/README.md). [Índice del nivel 14](etapa-4/nivel-14/README.md). [Índice del nivel 15](etapa-5/nivel-15/README.md).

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

## Etapa 2 · Repaso de entrada

| Referencia | Contenido desarrollado | Evidencia | Ampliación reservada |
|---|---|---|---|
| [E2.Inicio](etapa-2/inicio/README.md) | Prueba de entrada y repaso mínimo de funciones, préstamos y Cargo | Prueba con respuestas | Etapa 1, desarrollo completo |

## Nivel 4 · Modelado de datos

| Referencia | Contenido desarrollado | Evidencia | Ampliación reservada |
|---|---|---|---|
| [E2.N4.01](etapa-2/nivel-4/01.md) | Structs, campos, actualización, structs tupla y unidad | Programa ficha y taller | N13, disposición en memoria |
| [E2.N4.02](etapa-2/nivel-4/02.md) | Métodos, tres formas de self y funciones asociadas | Programa cantidad y taller | N5, métodos de un trait |
| [E2.N4.03](etapa-2/nivel-4/03.md) | derive de Debug, Clone, Copy, PartialEq y Default. dbg! | Programa comparar y taller | N5, implementarlos a mano |
| [E2.N4.04](etapa-2/nivel-4/04.md) | Enums con datos y estados imposibles | Programa movimientos y taller | N5, objetos trait |
| [E2.N4.05](etapa-2/nivel-4/05.md) | Patrones, guardas, exhaustividad, let else y matches! | Programa ordenes y taller | N14, patrones en macros |
| [E2.N4.06](etapa-2/nivel-4/06.md) | Option, map, and_then, as_ref y take | Programa buscar y taller | N7, listas enlazadas |
| [E2.N4.07](etapa-2/nivel-4/07.md) | Result, operador ? y fallo frente a pánico | Programa cantidades y taller | N6, contexto y causas |
| [E2.N4.08](etapa-2/nivel-4/08.md) | Errores propios con enums | Programa errores y taller | N5, trait Error. N6, thiserror |
| [E2.N4.09](etapa-2/nivel-4/09.md) | Módulos, privacidad e invariantes de un tipo | Programa almacen y taller | N6, varios archivos |
| [E2.N4.10](etapa-2/nivel-4/10.md) | Proyecto · Inventario | Biblioteca, terminal y siete pruebas | N6, persistencia |
| [E2.N4.11](etapa-2/nivel-4/11.md) | Evaluación y soluciones | Aparcamiento con pruebas | N5, abstracciones |

## Nivel 5 · Abstracciones y colecciones

| Referencia | Contenido desarrollado | Evidencia | Ampliación reservada |
|---|---|---|---|
| [E2.N5.01](etapa-2/nivel-5/01.md) | Traits, métodos por defecto, Display y regla del huérfano | Programa mostrar y taller | N11, traits avanzados |
| [E2.N5.02](etapa-2/nivel-5/02.md) | Genéricos, límites, where y monomorfización | Programas mayor y pila, y taller | N11, constantes genéricas |
| [E2.N5.03](etapa-2/nivel-5/03.md) | From, FromStr, Error, Ord y Hash | Programas dinero, conversiones y version | N6, thiserror |
| [E2.N5.04](etapa-2/nivel-5/04.md) | Tiempos de vida en tipos y 'static | Programa analizador y taller | N11, tiempos de vida avanzados |
| [E2.N5.05](etapa-2/nivel-5/05.md) | Cierres, capturas, Fn, FnMut y FnOnce | Programa filtros y taller | N8, cierres entre hilos |
| [E2.N5.06](etapa-2/nivel-5/06.md) | Iteradores, pereza, adaptadores y consumidores | Programa ventas y taller | N8, iteración paralela |
| [E2.N5.07](etapa-2/nivel-5/07.md) | UTF-8, caracteres, cortes y normalización | Programa limpiar y taller | N12, codificaciones |
| [E2.N5.08](etapa-2/nivel-5/08.md) | HashMap, BTreeMap, conjuntos, VecDeque y entry | Programas turno e indice, y taller | N7, tablas hash por dentro |
| [E2.N5.09](etapa-2/nivel-5/09.md) | Box, tipos recursivos, Deref y Drop | Programas expresion y arbol | N7, árboles a fondo |
| [E2.N5.10](etapa-2/nivel-5/10.md) | Rc, RefCell, ciclos y Weak | Programas pizarra y compartir | N7, índices. N8, Arc y Mutex |
| [E2.N5.11](etapa-2/nivel-5/11.md) | Objetos trait, dyn y Box de errores | Programa avisos y taller | N13, coste del despacho |
| [E2.N5.12](etapa-2/nivel-5/12.md) | Proyecto · Biblioteca con búsquedas | Catálogo, índice y ocho pruebas | N6, archivos. N7, identificadores |
| [E2.N5.13](etapa-2/nivel-5/13.md) | Evaluación y soluciones | Intérprete de notación polaca inversa | N6, proyectos |

## Nivel 6 · Ingeniería de software

| Referencia | Contenido desarrollado | Evidencia | Ampliación reservada |
|---|---|---|---|
| [E2.N6.01](etapa-2/nivel-6/01.md) | Varios archivos, biblioteca y ejecutable, pub(crate) y reexportación | Inventario repartido en módulos | N11, macros exportadas |
| [E2.N6.02](etapa-2/nivel-6/02.md) | SemVer, features, Cargo.lock, evaluación de crates y edad mínima | Fichas de tres crates | N9, dependencias de servicios |
| [E2.N6.03](etapa-2/nivel-6/03.md) | Espacios de trabajo, lints y perfiles compartidos | Espacio con dos paquetes | N13, ajuste de perfiles |
| [E2.N6.04](etapa-2/nivel-6/04.md) | Lectura por líneas, Path, búferes y escritura segura | Programa diario y copias numeradas | N9, bases de datos. N10, sistema |
| [E2.N6.05](etapa-2/nivel-6/05.md) | Entrada y salidas estándar, códigos de salida, entorno y clap | Programas numerar y saludar | N10, procesos y señales |
| [E2.N6.06](etapa-2/nivel-6/06.md) | serde, JSON, TOML, validación al leer y versiones de formato | Programas receta y configuracion | N9, API y bases de datos |
| [E2.N6.07](etapa-2/nivel-6/07.md) | Contexto, causas, thiserror y anyhow | Programas contexto y variantes | N9, errores en servicios |
| [E2.N6.08](etapa-2/nivel-6/08.md) | Pruebas de integración, propiedades y assert_matches! | Compresor con proptest | N13, fuzzing |
| [E2.N6.09](etapa-2/nivel-6/09.md) | rustdoc, ejemplos comprobados y guía de inicio | Documentación de Fecha y Dinero | N14, documentar una API pública |
| [E2.N6.10](etapa-2/nivel-6/10.md) | Ramas, revisión, conflictos e integración continua | Script de comprobación | N9, despliegue |
| [E2.N6.11](etapa-2/nivel-6/11.md) | Versiones, licencias, registro de cambios y crates.io | Análisis de cuatro cambios | N14, compatibilidad de una API |
| [E2.N6.12](etapa-2/nivel-6/12.md) | Proyecto · Gestor de gastos | Espacio de trabajo con cuatro tipos de prueba | N9, versión web |
| [E2.N6.13](etapa-2/nivel-6/13.md) | Evaluación y soluciones | Contador de palabras | N7, coste |

## Nivel 7 · Algoritmos y estructuras de datos

| Referencia | Contenido desarrollado | Evidencia | Ampliación reservada |
|---|---|---|---|
| [E2.N7.01](etapa-2/nivel-7/01.md) | O grande, peor caso, coste amortizado y memoria | Programa medir y taller | N13, medición rigurosa |
| [E2.N7.02](etapa-2/nivel-7/02.md) | Búsqueda binaria e invariantes de bucle | Programas binaria y barco | N13, verificación |
| [E2.N7.03](etapa-2/nivel-7/03.md) | Recursión, inducción y pila de llamadas | Programa arbol y Hanói | N12, memoria del proceso |
| [E2.N7.04](etapa-2/nivel-7/04.md) | Inserción, mezcla, rápida y estabilidad | Programas ordenar y estable | N8, ordenación paralela |
| [E2.N7.05](etapa-2/nivel-7/05.md) | Pilas, colas, anillo y lista enlazada con Box | Programas lista y parentesis | N11, listas con unsafe |
| [E2.N7.06](etapa-2/nivel-7/06.md) | Mapa propio, choques, reparto y semilla | Programa mapa comparado con HashMap | N13, caché y memoria |
| [E2.N7.07](etapa-2/nivel-7/07.md) | Árbol de búsqueda, montículo, BTreeMap y BinaryHeap | Programas busqueda y monticulo | N13, elección por medición |
| [E2.N7.08](etapa-2/nivel-7/08.md) | Arena, índices con tipo, generaciones y slotmap | Programas categorias, arena y ranuras | N11, asignadores propios |
| [E2.N7.09](etapa-2/nivel-7/09.md) | Anchura, profundidad, Dijkstra y orden topológico | Programas metro y tareas | N15, grafos a gran escala |
| [E2.N7.10](etapa-2/nivel-7/10.md) | Voraz, vuelta atrás y programación dinámica | Programas cambio, reinas y distancia | N15, optimización |
| [E2.N7.11](etapa-2/nivel-7/11.md) | Proyecto · Planificador de rutas | Tres propiedades frente a Bellman-Ford | N9, servicio de rutas |
| [E2.N7.12](etapa-2/nivel-7/12.md) | Evaluación y cierre de la etapa | Caché de uso reciente | N8, concurrencia |

## Etapa 3 · Repaso de entrada

| Referencia | Contenido desarrollado | Evidencia | Ampliación reservada |
|---|---|---|---|
| [E3.Inicio](etapa-3/inicio/README.md) | Prueba de entrada y repaso mínimo de cierres, Rc, errores y genéricos | Prueba con respuestas | Etapas 1 y 2, desarrollo completo |

## Nivel 8 · Concurrencia y paralelismo

| Referencia | Contenido desarrollado | Evidencia | Ampliación reservada |
|---|---|---|---|
| [E3.N8.01](etapa-3/nivel-8/01.md) | Hilos, join, hilos con ámbito, concurrencia frente a paralelismo | Programa partes y taller | N13, medición rigurosa |
| [E3.N8.02](etapa-3/nivel-8/02.md) | Send, Sync y carreras de datos. Lectura de errores largos | Programa fronteras y taller | N11, unsafe impl |
| [E3.N8.03](etapa-3/nivel-8/03.md) | Canales mpsc y sync_channel, contrapresión y tuberías | Programas de tubería y respuesta | N9, canales asíncronos |
| [E3.N8.04](etapa-3/nivel-8/04.md) | Arc, Mutex, guardas, envenenamiento, RwLock y OnceLock | Contador compartido y taller | N9, cerrojos y esperas |
| [E3.N8.05](etapa-3/nivel-8/05.md) | Condvar, Barrier y esperas con plazo | Cola con límite hecha a mano | N9, Notify |
| [E3.N8.06](etapa-3/nivel-8/06.md) | Interbloqueos, carreras lógicas, secciones críticas e inanición | Transferencias en orden fijo | N10, transacciones |
| [E3.N8.07](etapa-3/nivel-8/07.md) | Atómicos: contadores, señales y try_update | Reparto por contador y taller | N11, órdenes de memoria |
| [E3.N8.08](etapa-3/nivel-8/08.md) | rayon, reparto por robo y ley de Amdahl | Programa comparado y taller | N13, medición y SIMD |
| [E3.N8.09](etapa-3/nivel-8/09.md) | Grupo de hilos y cierre ordenado con Drop | Grupo de hilos propio y taller | N9, apagado de servicios |
| [E3.N8.10](etapa-3/nivel-8/10.md) | Pruebas de choque, loom y reloj inyectado | Error encontrado por loom | N13, verificación |
| [E3.N8.11](etapa-3/nivel-8/11.md) | Proyecto · Procesador paralelo de archivos | Biblioteca, terminal y pruebas de igualdad con la versión secuencial | N9, cola de trabajos |
| [E3.N8.12](etapa-3/nivel-8/12.md) | Evaluación y soluciones | Tubería con cierre | N9, esperas |

## Nivel 9 · Programación asíncrona

| Referencia | Contenido desarrollado | Evidencia | Ampliación reservada |
|---|---|---|---|
| [E3.N9.01](etapa-3/nivel-9/01.md) | Trabajo de cálculo y de espera, tareas cooperativas | Comparación de esperas | N10, servidores |
| [E3.N9.02](etapa-3/nivel-9/02.md) | Futuros perezosos, async, .await, join! y Tokio | Programa cafes y taller | N9.09, funcionamiento interno |
| [E3.N9.03](etapa-3/nivel-9/03.md) | spawn, JoinHandle, JoinSet y spawn_blocking | Programa de tareas y taller | N10, una tarea por conexión |
| [E3.N9.04](etapa-3/nivel-9/04.md) | join!, try_join!, select!, timeout e interval | Servidor de sucesos y taller | N10, plazos encadenados |
| [E3.N9.05](etapa-3/nivel-9/05.md) | Cancelación, seguridad ante la cancelación y CancellationToken | Apagado en cinco pasos | N10, cierre de un servicio |
| [E3.N9.06](etapa-3/nivel-9/06.md) | mpsc, oneshot, broadcast, watch, Semaphore, Notify y actores | Programa actor y taller | N10, avisos en directo |
| [E3.N9.07](etapa-3/nivel-9/07.md) | Flujos, buffer_unordered y lotes | Descarga con límite y taller | N10, SSE |
| [E3.N9.08](etapa-3/nivel-9/08.md) | Métodos asíncronos en traits, Send, dyn y cierres async | Tres diseños comparados | N14, macros |
| [E3.N9.09](etapa-3/nivel-9/09.md) | Future, Poll, Waker, Pin y ejecutor propio | Futuro y ejecutor a mano | N11, Pin y unsafe |
| [E3.N9.10](etapa-3/nivel-9/10.md) | Reloj parado, servicios fingidos y tracing | Pruebas sin esperas reales | N10, observación de un servicio |
| [E3.N9.11](etapa-3/nivel-9/11.md) | Proyecto · Cola de trabajos | Diez pruebas, prioridades, reintentos y apagado sin pérdidas | N10, idempotencia |
| [E3.N9.12](etapa-3/nivel-9/12.md) | Evaluación y soluciones | Descargas con límite y cancelación | N10, redes |

## Nivel 10 · Redes y backend

| Referencia | Contenido desarrollado | Evidencia | Ampliación reservada |
|---|---|---|---|
| [E3.N10.01](etapa-3/nivel-10/01.md) | IP, puertos, DNS, TCP y UDP | Eco y chat de dos personas | N15, protocolos industriales |
| [E3.N10.02](etapa-3/nivel-10/02.md) | Longitud delante, orden de bytes, máximos y crate bytes | Protocolo propio probado byte a byte | N13, análisis sin copias |
| [E3.N10.03](etapa-3/nivel-10/03.md) | HTTP, métodos, estados y cabeceras | Servidor mínimo a mano | N15, HTTP a gran escala |
| [E3.N10.04](etapa-3/nivel-10/04.md) | axum: rutas, extractores, estado y errores | Catálogo en memoria y taller | N14, macros de marcos web |
| [E3.N10.05](etapa-3/nivel-10/05.md) | Tablas, claves, uniones, índices y NULL | Consola SQL y taller | N15, bases distribuidas |
| [E3.N10.06](etapa-3/nivel-10/06.md) | SQLx, bind, reserva, transacciones y migraciones | Transferencia que se deshace | N15, consistencia entre servicios |
| [E3.N10.07](etapa-3/nivel-10/07.md) | reqwest, plazos, espera creciente e idempotencia | Cobro repetido sin cobrar dos veces | N15, sistemas distribuidos |
| [E3.N10.08](etapa-3/nivel-10/08.md) | Argon2, sesiones, permisos, secretos y TLS | Programa claves y taller | N15, seguridad ofensiva y criptografía |
| [E3.N10.09](etapa-3/nivel-10/09.md) | Capas de tower, límites, trazas, métricas y salud | Rechazo de exceso de carga | N13, perfiles de rendimiento |
| [E3.N10.10](etapa-3/nivel-10/10.md) | SSE, WebSocket y gRPC. gRPC, solo lectura | Sala de conversación | N15, comunicación entre servicios |
| [E3.N10.11](etapa-3/nivel-10/11.md) | Pruebas con base real, configuración, contenedor y cierre | Cierre con una petición a medias | N15, operación a escala |
| [E3.N10.12](etapa-3/nivel-10/12.md) | Proyecto · API de la biblioteca | Diez pruebas y cinco roturas detectadas | N15, varias máquinas |
| [E3.N10.13](etapa-3/nivel-10/13.md) | Evaluación y cierre de la etapa | Acortador de direcciones | N11, Rust por dentro |

## Etapa 4 · Repaso de entrada

| Referencia | Contenido desarrollado | Evidencia | Ampliación reservada |
|---|---|---|---|
| [E4.Inicio](etapa-4/inicio/README.md) | Prueba de entrada y repaso mínimo sobre una biblioteca pequeña: contratos de tipos, memoria, errores y pruebas | Prueba con respuestas y taller | Etapas 1 a 3, desarrollo completo |

## Nivel 11 · Rust avanzado

| Referencia | Contenido desarrollado | Evidencia | Ampliación reservada |
|---|---|---|---|
| [E4.N11.01](etapa-4/nivel-11/01.md) | Coherencia, tipos asociados, GAT, supertraits y límites de orden superior | Programa extender y taller | N14, traits como límites de arquitectura |
| [E4.N11.02](etapa-4/nivel-11/02.md) | const fn, bloques const y genéricos constantes | Matriz con dimensiones en el tipo | N12, ajustes al construir |
| [E4.N11.03](etapa-4/nivel-11/03.md) | Varianza, for<'a>, captura en impl Trait y 'static | Programa analizador y taller | N12, memoria prestada del sistema |
| [E4.N11.04](etapa-4/nivel-11/04.md) | Estados en el tipo, PhantomData y unidades | Pedido con estados | N14, reglas del negocio en tipos |
| [E4.N11.05](etapa-4/nivel-11/05.md) | Alineación, nichos, tipos sin tamaño y tipos vacíos | Programa formas y taller | N13, disposición y caché |
| [E4.N11.06](etapa-4/nivel-11/06.md) | macro_rules!, higiene y evaluación única | Macro mapa y taller | N11.07, macros procedimentales |
| [E4.N11.07](etapa-4/nivel-11/07.md) | Derives con syn y quote, atributos propios y trybuild | Derive propio con errores claros | N15, analizadores de código |
| [E4.N11.08](etapa-4/nivel-11/08.md) | Contrato de unsafe, punteros crudos, UB y Miri | Partir una rebanada en dos | N12, unsafe con el sistema |
| [E4.N11.09](etapa-4/nivel-11/09.md) | Vec propio: Layout, NonNull, MaybeUninit y pánicos | Colección revisada con Miri | N13, asignadores y arenas |
| [E4.N11.10](etapa-4/nivel-11/10.md) | UnsafeCell, órdenes de memoria y cerrojo propio | Cerrojo revisado con Miri | N13, coste de compartir |
| [E4.N11.11](etapa-4/nivel-11/11.md) | API pública, versiones semánticas y retirada de funciones | Lista de revisión y taller | N14, cambiar entre servicios |
| [E4.N11.12](etapa-4/nivel-11/12.md) | Proyecto · Colección propia | Anillo con cuatro bloques unsafe, modelo, Miri y derive | N12, uso sin biblioteca estándar |
| [E4.N11.13](etapa-4/nivel-11/13.md) | Evaluación y soluciones | Cien puntos con soluciones razonadas | N12, sistema operativo |

## Nivel 12 · Programación de sistemas

| Referencia | Contenido desarrollado | Evidencia | Ampliación reservada |
|---|---|---|---|
| [E4.N12.01](etapa-4/nivel-12/01.md) | Fases de compilación, MIR, enlazado, símbolos y destinos | Mirar cada fase y taller | N13, tiempo de compilación |
| [E4.N12.02](etapa-4/nivel-12/02.md) | Procesos, argumentos, tuberías, finalización y señales | Programas de tubería e hijos | N12.11, intérprete |
| [E4.N12.03](etapa-4/nivel-12/03.md) | Páginas, memoria virtual y archivos proyectados | Programa mapear y taller | N13, cachés |
| [E4.N12.04](etapa-4/nivel-12/04.md) | write, sync, renombrado y diario con suma de control | Diario que se recupera de un corte | N14, bandeja de salida |
| [E4.N12.05](etapa-4/nivel-12/05.md) | FFI: textos, funciones de vuelta, propiedad y repr(C) | qsort y objeto de C con Drop | N14, convivencia con C++ |
| [E4.N12.06](etapa-4/nivel-12/06.md) | build.rs, compilar C y generar Rust | Paquete medidas | N12.08, opciones de compilación |
| [E4.N12.07](etapa-4/nivel-12/07.md) | E/S no bloqueante, sondeo y máquinas de estados | Servidor de un hilo | N15, servidores a gran escala |
| [E4.N12.08](etapa-4/nivel-12/08.md) | core, alloc, no_std y opciones que se suman | Biblioteca fijo para dos mundos | N15, embebidos |
| [E4.N12.09](etapa-4/nivel-12/09.md) | Registros, convenio de llamadas, lectura y asm! | Leer ensamblador y taller | N13, vectorización |
| [E4.N12.10](etapa-4/nivel-12/10.md) | Trazas, depurador, volcados y sanitizers | Autopsia de un programa | N13, perfiladores |
| [E4.N12.11](etapa-4/nivel-12/11.md) | Proyecto · Intérprete de órdenes | Tuberías, redirecciones, segundo plano y pruebas con procesos | N15, sistemas operativos |
| [E4.N12.12](etapa-4/nivel-12/12.md) | Evaluación y soluciones | Cien puntos con soluciones razonadas | N13, rendimiento |

## Nivel 13 · Rendimiento y optimización

| Referencia | Contenido desarrollado | Evidencia | Ampliación reservada |
|---|---|---|---|
| [E4.N13.01](etapa-4/nivel-13/01.md) | Medidas, ruido, black_box, criterion y significado | Medidor propio y banco | N13.02, dónde mirar |
| [E4.N13.02](etapa-4/nivel-13/02.md) | Perfiladores, gráficos de llamas y ley de Amdahl | Culpable encontrado y arreglado | N14, trazas entre servicios |
| [E4.N13.03](etapa-4/nivel-13/03.md) | Líneas de caché, predicción y disposición por columnas | Programa disposicion y taller | N15, videojuegos y cálculo |
| [E4.N13.04](etapa-4/nivel-13/04.md) | Reservas, reutilización, Cow, arenas y asignadores | Contador de reservas | N15, embebidos |
| [E4.N13.05](etapa-4/nivel-13/05.md) | Límites, inlining y ajustes del perfil | Comparación de ensamblador | N13.06, vectorización |
| [E4.N13.06](etapa-4/nivel-13/06.md) | Vectorización automática, SIMD y elección al ejecutar | Buscador probado contra el sencillo | N15, gráficos y cálculo |
| [E4.N13.07](etapa-4/nivel-13/07.md) | Falsa compartición, reparto y eficiencia por núcleo | Cinco maneras de contar | N15, computación paralela |
| [E4.N13.08](etapa-4/nivel-13/08.md) | Percentiles, colas, contrapresión y prueba de carga | Simulador de cola | N14, fiabilidad |
| [E4.N13.09](etapa-4/nivel-13/09.md) | Tiempo de compilación, genéricos y tamaño | Medidas con cada ajuste | N14, integración continua |
| [E4.N13.10](etapa-4/nivel-13/10.md) | Proyecto · Analizador optimizado | Cuatro versiones con pruebas de igualdad y medidas | N15, bases de datos |
| [E4.N13.11](etapa-4/nivel-13/11.md) | Evaluación y soluciones | Cien puntos con soluciones razonadas | N14, arquitectura |

## Nivel 14 · Arquitectura profesional

| Referencia | Contenido desarrollado | Evidencia | Ampliación reservada |
|---|---|---|---|
| [E4.N14.01](etapa-4/nivel-14/01.md) | Requisitos con números, opciones y registros de decisión | Decisión escrita y taller | N14.10, decisión aplicada |
| [E4.N14.02](etapa-4/nivel-14/02.md) | Capas, puertos, adaptadores y dependencias vigiladas | Error del compilador ante una mala dependencia | N15, según especialidad |
| [E4.N14.03](etapa-4/nivel-14/03.md) | Valores, entidades, agregados y reglas del negocio | Propiedad que ataca las reglas | N14.10, dominio completo |
| [E4.N14.04](etapa-4/nivel-14/04.md) | Sucesos, bandeja de salida, idempotencia y orden | Red que falla en 81 guiones | N15, registros distribuidos |
| [E4.N14.05](etapa-4/nivel-14/05.md) | Particiones, mayorías, consenso y permisos con caducidad | Simulador de partición | N15, bases distribuidas |
| [E4.N14.06](etapa-4/nivel-14/06.md) | Objetivos, tiempos máximos, reintentos, cortacircuitos y degradación | Programa reintentos y taller | N15, operación a escala |
| [E4.N14.07](etapa-4/nivel-14/07.md) | Modelo de amenazas, auditoría de dependencias, fuzzing y secretos | Fallo encontrado por fuzzing | N15, seguridad ofensiva y criptografía |
| [E4.N14.08](etapa-4/nivel-14/08.md) | Formatos compatibles, migraciones, sustitución gradual y ediciones | Pruebas con mensajes antiguos | N15, según especialidad |
| [E4.N14.09](etapa-4/nivel-14/09.md) | Revisión, propuestas y código abierto | Cambio partido en tres y taller | N15, contribuir en un campo |
| [E4.N14.10](etapa-4/nivel-14/10.md) | Proyecto · Biblioteca de varios servicios | Uno o dos procesos, cortes en cada byte y pruebas con procesos | N15, base de datos propia |
| [E4.N14.11](etapa-4/nivel-14/11.md) | Evaluación y cierre de la etapa | Sistema de reservas de salas | N15, elegir especialidad |

## Etapa 5 · Repaso de entrada

| Referencia | Contenido desarrollado | Evidencia | Ampliación reservada |
|---|---|---|---|
| [E5.Inicio](etapa-5/inicio/README.md) | Prueba de entrada, programa con las piezas del lenguaje, términos dados por sabidos y guía para elegir | Lector de notas con respuestas | Preguntas de entrada de cada itinerario |

## Nivel 15 · Especialización

Ocho itinerarios independientes, sin orden entre ellos.

### A · Motores de bases de datos

| Referencia | Contenido desarrollado | Evidencia | Ampliación reservada |
|---|---|---|---|
| [E5.N15.A1](etapa-5/nivel-15/a-bases-de-datos/01.md) | Registros, páginas, huecos y caché de páginas | Archivo leído página a página | A3, qué pasa si se corta |
| [E5.N15.A2](etapa-5/nivel-15/a-bases-de-datos/02.md) | Árbol B y árbol LSM construidos, coste de leer y de escribir | Comparación contra BTreeMap | A5, elección aplicada |
| [E5.N15.A3](etapa-5/nivel-15/a-bases-de-datos/03.md) | Diario, recuperación, aislamiento y conflictos | Cortes provocados a propósito | A5, cortes en cada byte |
| [E5.N15.A4](etapa-5/nivel-15/a-bases-de-datos/04.md) | Análisis de la consulta, planes, índices y costes | Planes comparados | E, compilar lenguajes completos |
| [E5.N15.A5](etapa-5/nivel-15/a-bases-de-datos/05.md) | Proyecto · Base de datos clave-valor con transacciones y recuperación | Pruebas de corte, criterios y proyecto propio | Fuera del libro, réplicas y SQL completo |

### B · Sistemas embebidos

| Referencia | Contenido desarrollado | Evidencia | Ampliación reservada |
|---|---|---|---|
| [E5.N15.B1](etapa-5/nivel-15/b-embebidos/01.md) | Mapa de memoria, registros, volatile y arranque | Luz encendida en una placa emulada | D1, arranque de un núcleo |
| [E5.N15.B2](etapa-5/nivel-15/b-embebidos/02.md) | Estados en los tipos, I2C, embedded-hal y controladores portables | Controlador probado sin placa | B5, controlador integrado |
| [E5.N15.B3](etapa-5/nivel-15/b-embebidos/03.md) | Interrupciones, secciones críticas y latencia | Datos compartidos sin pérdidas | B4, espera asíncrona |
| [E5.N15.B4](etapa-5/nivel-15/b-embebidos/04.md) | Embassy, tareas sin memoria dinámica y consumo | Tareas en marcha y cálculo de la pila | B5, aparato completo |
| [E5.N15.B5](etapa-5/nivel-15/b-embebidos/05.md) | Proyecto · Estación de sensores | Programa en placa emulada, criterios y proyecto propio | Fuera del libro, placa física y certificación |

### C · WebAssembly y web

| Referencia | Contenido desarrollado | Evidencia | Ampliación reservada |
|---|---|---|---|
| [E5.N15.C1](etapa-5/nivel-15/c-webassembly/01.md) | Módulos, memoria lineal, importaciones y límites | Texto pasado a mano al navegador | C2, puente automático |
| [E5.N15.C2](etapa-5/nivel-15/c-webassembly/02.md) | wasm-bindgen, objetos, errores, promesas y coste de cruzar | Medida de cruces | C5, frontera diseñada |
| [E5.N15.C3](etapa-5/nivel-15/c-webassembly/03.md) | Señales, Leptos y estado separado de la vista | Lista reactiva probada en navegador | C5, aplicación completa |
| [E5.N15.C4](etapa-5/nivel-15/c-webassembly/04.md) | Componentes, WIT, permisos, combustible y extensiones ajenas | Extensión que se porta mal y se para | G4, aislamiento con procesos |
| [E5.N15.C5](etapa-5/nivel-15/c-webassembly/05.md) | Proyecto · Editor de imágenes en el navegador | Filtros con pruebas, criterios y proyecto propio | F4, gráficos con la GPU |

### D · Núcleos y Linux

| Referencia | Contenido desarrollado | Evidencia | Ampliación reservada |
|---|---|---|---|
| [E5.N15.D1](etapa-5/nivel-15/d-nucleos/01.md) | Arranque, puerto serie y pruebas en una máquina emulada | Núcleo que saluda | D2, memoria |
| [E5.N15.D2](etapa-5/nivel-15/d-nucleos/02.md) | Excepciones, tablas de páginas y asignador propio | Fallo capturado y mapa de direcciones | D3, espacio por proceso |
| [E5.N15.D3](etapa-5/nivel-15/d-nucleos/03.md) | Cambio de contexto, planificación y llamadas al sistema | Tareas que no colaboran | D5, núcleo completo |
| [E5.N15.D4](etapa-5/nivel-15/d-nucleos/04.md) | Módulo de Linux en Rust y observación con eBPF | Módulo cargado en Linux 7.0 en máquina virtual | Fuera del libro, controladores reales |
| [E5.N15.D5](etapa-5/nivel-15/d-nucleos/05.md) | Proyecto · Núcleo mínimo | Programa malintencionado contenido, criterios y proyecto propio | Fuera del libro, varios procesadores y disco |

### E · Compiladores y lenguajes

| Referencia | Contenido desarrollado | Evidencia | Ampliación reservada |
|---|---|---|---|
| [E5.N15.E1](etapa-5/nivel-15/e-compiladores/01.md) | Léxico, gramática, precedencia de Pratt y errores señalados | Árbol y error con flecha | E2, significado de los nombres |
| [E5.N15.E2](etapa-5/nivel-15/e-compiladores/02.md) | Ámbitos, unificación e inferencia | Tipos deducidos sin escribirlos | E3, código sin tipos |
| [E5.N15.E3](etapa-5/nivel-15/e-compiladores/03.md) | SSA con parámetros de bloque, propagación, código muerto y copias | Pasos antes y después | E4, destino final |
| [E5.N15.E4](etapa-5/nivel-15/e-compiladores/04.md) | Máquina virtual, Cranelift, objeto y enlazado | Ejecutable independiente y medida | E5, comparación de caminos |
| [E5.N15.E5](etapa-5/nivel-15/e-compiladores/05.md) | Proyecto · Un lenguaje pequeño | Cuatrocientos programas al azar, criterios y proyecto propio | Fuera del libro, memoria dinámica y depurador |

### F · Videojuegos y gráficos

| Referencia | Contenido desarrollado | Evidencia | Ampliación reservada |
|---|---|---|---|
| [E5.N15.F1](etapa-5/nivel-15/f-videojuegos/01.md) | Paso fijo, interpolación, entrada y fases del juego | Cinco ritmos con un solo resultado | F5, fases en un juego completo |
| [E5.N15.F2](etapa-5/nivel-15/f-videojuegos/02.md) | ECS propio y Bevy, consultas, orden y caché | Cien enemigos en los dos motores | F5, reglas como complemento |
| [E5.N15.F3](etapa-5/nivel-15/f-videojuegos/03.md) | Vectores, transformaciones, colisiones por ejes y saltos | Medio millón de pasos sin atravesar paredes | Fuera del libro, física de cuerpos rígidos |
| [E5.N15.F4](etapa-5/nivel-15/f-videojuegos/04.md) | Vértices, fragmentos, instancias, WGSL y efectos de pantalla | Ciudad reflejada y prueba de la imagen | Fuera del libro, iluminación 3D |
| [E5.N15.F5](etapa-5/nivel-15/f-videojuegos/05.md) | Proyecto · Un juego completo | Robot que juega, publicación, criterios y proyecto propio | Fuera del libro, sonido y consolas |

### G · Seguridad y criptografía

| Referencia | Contenido desarrollado | Evidencia | Ampliación reservada |
|---|---|---|---|
| [E5.N15.G1](etapa-5/nivel-15/g-seguridad/01.md) | Alcance autorizado, fronteras de confianza, revisión de dependencias e informe | Paquete con cuatro problemas | G2, búsqueda automática |
| [E5.N15.G2](etapa-5/nivel-15/g-seguridad/02.md) | Fuzzing guiado, oráculos, casos mínimos y Miri | Lector roto y versión resistente | E1, desbordamiento del analizador |
| [E5.N15.G3](etapa-5/nivel-15/g-seguridad/03.md) | Cifrado autenticado, nonces, Argon2, firmas y secretos en memoria | Archivo cifrado atacado con pruebas | Fuera del libro, protocolos y claves públicas a escala |
| [E5.N15.G4](etapa-5/nivel-15/g-seguridad/04.md) | Mínimo privilegio, procesos aislados, Landlock, Job Objects y secretos | Obrero encerrado que intenta salir | C4, aislamiento con WebAssembly |
| [E5.N15.G5](etapa-5/nivel-15/g-seguridad/05.md) | Proyecto · Auditoría de una aplicación | Ocho ataques contra dos versiones, criterios y proyecto propio | Fuera del libro, sistemas ajenos con permiso |

### H · Datos e inteligencia artificial

| Referencia | Contenido desarrollado | Evidencia | Ampliación reservada |
|---|---|---|---|
| [E5.N15.H1](etapa-5/nivel-15/h-datos-ia/01.md) | Datos por columnas, Arrow, Parquet, Polars y consultas perezosas | Tres preguntas y un plan de ejecución | A4, planificador por dentro |
| [E5.N15.H2](etapa-5/nivel-15/h-datos-ia/02.md) | PyO3, NumPy sin copias, cesión del GIL y distribución | Extensión comparada con Python | Fuera del libro, publicar en PyPI |
| [E5.N15.H3](etapa-5/nivel-15/h-datos-ia/03.md) | Gradiente, propagación hacia atrás, red propia, sobreajuste y freno | Gradiente comprobado y tabla de grados | H4, bibliotecas |
| [E5.N15.H4](etapa-5/nivel-15/h-datos-ia/04.md) | Candle, ONNX, lotes, colas, percentiles y cuantización | Servidor de cifras y tabla de bits | Fuera del libro, modelos de lenguaje |
| [E5.N15.H5](etapa-5/nivel-15/h-datos-ia/05.md) | Proyecto · Un servicio que predice | Referencia, examen por grupos, criterios y proyecto propio | Fuera del libro, vigilancia continua |

## Criterio para seguir escribiendo

1. Buscar el término y sus equivalentes en el mapa. Si existe, formular qué habilidad nueva adquirirá el lector. Evitar copiar la explicación y el ejercicio originales.
2. Al abrir una etapa, incluir una prueba de entrada y recuperar en el propio tomo solo las definiciones, herramientas y ejemplos mínimos para resolverla. Ningún enlace a otra etapa debe ser obligatorio.
3. Marcar las menciones breves como recordatorios. Mantener una única explicación principal por concepto y enlazarla para quien quiera profundizar.
4. Antes de cerrar un capítulo, registrar aquí su alcance real, evidencia y frontera con los siguientes niveles. Revisar los enlaces y comprobar los ejemplos ejecutables.
5. Dar a cada capítulo el mismo recorrido: pregunta de partida, predicción, experimento, por qué y para qué, fallo provocado, repaso rápido y taller con solución razonada.
