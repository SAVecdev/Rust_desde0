"""Se ejecuta con: python -m unittest discover pruebas"""
import random
import unittest

import numpy as np
import veloz


def distancia_lenta(a, b):
    """La misma cuenta en Python. Lenta, y fácil de creer."""
    fila = list(range(len(b) + 1))
    for i, x in enumerate(a, 1):
        nueva = [i]
        for j, y in enumerate(b, 1):
            nueva.append(min(fila[j - 1] + (x != y), nueva[-1] + 1, fila[j] + 1))
        fila = nueva
    return fila[-1]


class Pruebas(unittest.TestCase):
    def test_distancia_igual_que_en_python(self):
        azar = random.Random(7)
        for _ in range(500):
            a, b = ("".join(azar.choices("abñ🦀", k=azar.randrange(9))) for _ in "ab")
            self.assertEqual(veloz.distancia(a, b), distancia_lenta(a, b), (a, b))

    def test_media_igual_que_numpy(self):
        x = np.random.default_rng(7).normal(size=1000)
        for ancho in (1, 7, 1000):
            esperada = np.convolve(x, np.ones(ancho) / ancho, mode="valid")
            np.testing.assert_allclose(veloz.media_movil(x, ancho), esperada, atol=1e-12)

    def test_los_errores_son_de_python(self):
        with self.assertRaisesRegex(ValueError, "entre 1 y 3"):
            veloz.media_movil(np.zeros(3), 9)
        with self.assertRaises(TypeError):
            veloz.media_movil(np.zeros(3, dtype=np.int32), 1)
        with self.assertRaises(Exception):
            veloz.media_movil(np.zeros(10)[::2], 1)

    def test_primos(self):
        self.assertEqual(veloz.primos(100, 1), 25)
        self.assertEqual(veloz.primos(100_000, 7), 9592)


if __name__ == "__main__":
    unittest.main()
