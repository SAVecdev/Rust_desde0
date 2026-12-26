# Etapa 4 · Dominio avanzado

[Libro](../README.md) · [Mapa](../MAPA.md)

Hasta aquí has usado piezas que otros construyeron: `Vec`, `Arc`, las macros, el sistema de archivos, un almacén con pruebas. En esta etapa **abres las piezas**. Verás cómo están hechas, qué prometen por dentro y cuánto cuestan, y construirás algunas tú.

Es la etapa del «¿y por qué funciona?». Por eso casi todo se comprueba: el código `unsafe` con Miri, la duración de los datos cortándoles la luz, la velocidad con mediciones y los sistemas rompiéndoles la red.

Puedes empezar aquí si escribes programas en Rust sin pelearte con los préstamos. El repaso de entrada parte de una biblioteca mínima y recupera lo que necesitas para modificarla.

* [Repaso de entrada](inicio/README.md)
* [Nivel 11 · Rust avanzado](nivel-11/README.md)
* [Nivel 12 · Programación de sistemas](nivel-12/README.md)
* [Nivel 13 · Rendimiento y optimización](nivel-13/README.md)
* [Nivel 14 · Arquitectura profesional](nivel-14/README.md)

Los cuatro niveles están completos. Cada uno termina con un proyecto y una evaluación con soluciones razonadas.

| Al terminar… | Podrás | Proyecto |
|---|---|---|
| Nivel 11 | Escribir macros, `unsafe` con promesas demostradas y atómicos con el orden justo | Colección propia |
| Nivel 12 | Tratar con el sistema operativo: archivos que sobreviven a cortes, procesos, C y programas sin biblioteca estándar | Intérprete de órdenes |
| Nivel 13 | Medir bien, encontrar lo lento y mejorarlo sin romperlo | Analizador optimizado |
| Nivel 14 | Decidir la forma de un sistema, y qué pasa cuando falla o cambia | Biblioteca de varios servicios |

¿En qué orden? El 11 es la base del 12, que usa `unsafe` en varios capítulos. El 13 y el 14 se pueden leer por separado. Si tu trabajo es diseñar servicios, empieza por el 14 y vuelve atrás cuando algo te pique la curiosidad.
