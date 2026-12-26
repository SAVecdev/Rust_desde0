#ifndef MEDIDAS_H
#define MEDIDAS_H

#include <stddef.h>

typedef struct {
    double minimo;
    double maximo;
    double media;
} medidas_resumen;

/* Devuelve 0 si todo va bien y 1 si no hay datos.
   No escribe en `salida` si falla. */
int medidas_resumir(const double *datos, size_t cuantos, medidas_resumen *salida);

#endif
