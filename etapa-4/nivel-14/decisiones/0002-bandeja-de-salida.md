# 2. Los avisos salen de una bandeja

**Fecha:** 2026-12-26. **Estado:** aceptada.

## Contexto

Cada préstamo debe producir un aviso. El servicio de avisos se cae alguna
vez. Prestar libros no puede depender de él, y ningún aviso se puede perder.
Hay un solo consumidor y menos de un préstamo por segundo.

## Opciones

* Llamar a avisos al prestar. Si está caído, o falla el préstamo o se pierde.
* Guardar el aviso junto al préstamo y repartirlo después.
* Una cola externa. Otra pieza que instalar, vigilar y actualizar.

## Decisión

El préstamo y su aviso se guardan en la misma línea del diario. Un hilo
reparte lo pendiente, por orden, hasta que avisos lo confirma.

## Consecuencias

* Bien: prestar funciona con avisos apagado, y no se pierde nada.
* Mal: un aviso puede llegar dos veces. Avisos tiene que reconocerlos.
* Mal: un aviso que falla siempre detiene a los que van detrás.

## Se revisa si

Aparece un tercer consumidor, o pasamos de cien sucesos por segundo.
