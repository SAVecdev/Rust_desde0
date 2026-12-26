# Nivel 14 · Arquitectura profesional

> **Pregunta del nivel:** ¿cómo se organiza un sistema que cambia, que falla y en el que trabaja más gente?

En los niveles anteriores la pregunta era cómo hacer algo. En este es **qué** hacer, dónde poner cada pieza y qué estás dispuesto a perder. Hay menos código y más decisiones. Casi ninguna tiene una respuesta correcta para siempre, y todas tienen razones mejores y peores.

Cada idea aterriza en un proyecto pequeño y completo: una biblioteca que puede funcionar como un programa o como dos, y a la que se le corta la luz y la red una y otra vez.

## Qué necesitas saber al entrar

1. ¿Qué diferencia hay entre `impl Trait` y `dyn Trait`?
2. ¿Qué hace `thread::scope`?
3. ¿Cómo se convierte un struct en JSON con Serde?
4. ¿Cuándo está un dato de verdad en el disco?

**Respuestas.** 1. El primero elige el tipo al compilar, el segundo al ejecutar. 2. Crea hilos que pueden tomar prestadas variables locales. 3. Con `derive(Serialize)` y `serde_json::to_string`. 4. Tras `sync_all` o `sync_data`, no al terminar `write`.

No hace falta haber hecho los niveles 11 a 13. Lo que más ayuda es haber terminado algún proyecto de la etapa 2.

## Qué sabrás al salir

* Escribir requisitos que se comprueban y decisiones que se entienden dentro de un año.
* Poner límites que vigila el compilador.
* Expresar las reglas del negocio en tipos.
* Comunicar servicios sin perder ni repetir mensajes.
* Decidir qué pasa cuando la red se corta o algo va lento.
* Cambiar un sistema que está en uso.

## Índice

**Decidir**

1. [Decidir con restricciones](01.md)
2. [Límites y dependencias](02.md)
3. [El dominio en los tipos](03.md)

**Resistir**

4. [Eventos y mensajes](04.md)
5. [Sistemas distribuidos](05.md)
6. [Fiabilidad](06.md)
7. [Seguridad del software](07.md)

**Durar**

8. [Cambiar sin parar](08.md)
9. [Trabajar en equipo](09.md)

**Integrar**

10. [Proyecto: una biblioteca de varios servicios](10.md)
11. [Evaluación del nivel 14](11.md)

Los capítulos citan código del proyecto desde el primero. Compílalo antes de empezar y úsalo de mapa.

## Preparar el taller

```powershell
New-Item -ItemType Directory -Force "$HOME\practicas" | Out-Null
Copy-Item -Recurse .\etapa-4\nivel-14 "$HOME\practicas\nivel-14"
Set-Location "$HOME\practicas\nivel-14"
cargo test --workspace
```

Necesitas Rust 1.101 o posterior. Las pruebas abren puertos en `127.0.0.1`. Si Windows pregunta por el cortafuegos, no hace falta dar acceso a ninguna red.

| Paquete | Qué contiene | Depende de |
|---|---|---|
| `dominio` | Las reglas | Nadie |
| `aplicacion` | Lo que se puede pedir, y los traits que necesita | `dominio` |
| `adaptadores` | Diario en disco, JSON y red | Los dos |
| `servicios` | Los programas y sus pruebas | Los tres |
| `taller` | Experimentos de los capítulos 4 a 6 | |

En `decisiones` están los registros, y en `deny.toml` la política de dependencias.

## Cómo estudiar este nivel

* **Discute con el libro.** Si no estás de acuerdo con una decisión, escribe la tuya con sus consecuencias malas.
* **Rompe el proyecto.** Los fallos provocados son aquí más importantes que nunca.
* **Piensa en un sistema tuyo** en cada capítulo. Si no tienes, sirve uno que uses cada día.
* **Haz la predicción por escrito.** Las decisiones se aprenden comparando lo que esperabas con lo que pasó.

## Preguntas antes de separar un servicio

1. ¿Qué requisito no cumple estando junto?
2. ¿Quién lo mantendrá, y a qué hora?
3. ¿Qué hace cada uno cuando el otro no está?
4. ¿Se pueden actualizar por separado de verdad?
5. ¿Ya es un módulo con un límite limpio?

Si la quinta es «no», empieza por ahí.

## Las defensas, en orden

Tiempo máximo · Reintento con azar y solo si es seguro · Cortacircuitos · Límites · Degradar

## Errores que verás aquí

| Mensaje o síntoma | Capítulo |
|---|---|
| E0432 al usar un crate prohibido en el dominio | 2 |
| Avisos perdidos o repetidos | 4 |
| Dos valores tras un corte de red | 5 |
| Todo cae cuando algo va lento | 6 |
| `RUSTSEC-…` | 7 |
| «missing field», «unknown variant» | 8 |

## Glosario

| Término | Significado |
|---|---|
| **Agregado** | Grupo de datos que cambia junto para cumplir sus reglas |
| **Adaptador** | Pieza que cumple un puerto con una tecnología concreta |
| **ADR** | Registro corto de una decisión |
| **Bandeja de salida** | Mensajes pendientes guardados junto al cambio que los produce |
| **Consistencia eventual** | Las copias acaban iguales, pero no en todo momento |
| **Cortacircuitos** | Dejar de llamar a quien no contesta |
| **Idempotente** | Que hacerlo dos veces es como hacerlo una |
| **Mayoría** | Más de la mitad de las copias |
| **Modelo de amenazas** | Qué puede salir mal a propósito, y qué se hace |
| **Partición** | Corte de red que separa máquinas que siguen vivas |
| **Puerto** | Trait que define quien necesita algo |
| **SLO** | Objetivo de fiabilidad, con número |

---

[Nivel 13](../nivel-13/README.md) · [Etapa 4](../README.md)
