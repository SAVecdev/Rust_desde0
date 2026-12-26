#include "medidas.h"

int medidas_resumir(const double *datos, size_t cuantos, medidas_resumen *salida) {
    if (cuantos == 0) {
        return 1;
    }
    double minimo = datos[0], maximo = datos[0], suma = 0.0;
    for (size_t i = 0; i < cuantos; i++) {
        if (datos[i] < minimo) minimo = datos[i];
        if (datos[i] > maximo) maximo = datos[i];
        suma += datos[i];
    }
    salida->minimo = minimo;
    salida->maximo = maximo;
    salida->media = suma / (double)cuantos;
    return 0;
}
