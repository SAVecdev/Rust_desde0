# 1. El dominio no depende de nadie

**Fecha:** 2026-12-26. **Estado:** aceptada.

## Contexto

Las reglas de préstamo cambian por razones distintas que el formato de los archivos o el protocolo de red. Queremos probarlas sin disco ni red, y poder cambiar el almacén.

## Decisión

Un crate por capa. `dominio` no depende de nada. `aplicacion` define los traits que necesita. `adaptadores` los cumple. `servicios` los une.

## Consecuencias

* Bien: las reglas se prueban en milisegundos, y el compilador impide que el dominio use la red.
* Mal: hay que traducir entre tipos del dominio y del JSON. Son unas cien líneas aburridas.
* Mal: para seguir una petición hay que pasar por cuatro crates.

## Se revisa si

La traducción cuesta más de mantener que las reglas.
