"""Cuánto se gana, y cuándo no se gana nada."""
import threading
import time

import numpy as np
import veloz
from test_veloz import distancia_lenta


def cronometro(nombre, f, veces=5):
    mejor = min(_una(f) for _ in range(veces))
    print(f"{nombre:<44}{mejor * 1000:>10.2f} ms")


def _una(f):
    t = time.perf_counter()
    f()
    return time.perf_counter() - t


a, b = "murciélago" * 40, "relámpago" * 40
cronometro("distancia, Python", lambda: distancia_lenta(a, b))
cronometro("distancia, Rust", lambda: veloz.distancia(a, b))

x = np.random.default_rng(1).normal(size=2_000_000)
acumulada = lambda: (lambda c: (c[50:] - c[:-50]) / 50)(np.cumsum(np.concatenate([[0.0], x])))
cronometro("media móvil, NumPy", acumulada)
cronometro("media móvil, Rust", lambda: veloz.media_movil(x, 50))

pares = [("casa", "cosa")] * 100_000
cronometro("100 000 llamadas cortas, Rust", lambda: [veloz.distancia(*p) for p in pares])
cronometro("100 000 llamadas cortas, Python", lambda: [distancia_lenta(*p) for p in pares], 1)

for hilos in (1, 4):
    cronometro(f"primos hasta 3 millones, {hilos} hilo(s)", lambda: veloz.primos(3_000_000, hilos), 1)

# ¿Sigue vivo Python mientras Rust trabaja?
latidos = 0
trabajo = threading.Thread(target=veloz.primos, args=(6_000_000, 1))
trabajo.start()
while trabajo.is_alive():
    latidos += 1
    time.sleep(0.01)
print(f"Python ha seguido trabajando: {latidos > 10}")
