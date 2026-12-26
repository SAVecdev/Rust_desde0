# historial

Guarda las últimas `N` muestras de algo, sin pedir memoria al sistema, y las resume.

```rust
use historial::{Historial, Resumir};

#[derive(Resumir)]
struct Lectura {
    grados: f64,
    humedad: u8,
    #[resumir(omitir)]
    sensor: &'static str,
}

let mut ultimas: Historial<Lectura, 60> = Historial::nuevo();
ultimas.apuntar(Lectura { grados: 21.5, humedad: 40, sensor: "patio" });
ultimas.apuntar(Lectura { grados: 22.5, humedad: 38, sensor: "patio" });

let resumen = ultimas.resumen().expect("hay muestras");
assert_eq!(resumen.grados.media, 22.0);
```

* La capacidad es parte del tipo. Al llenarse, cada muestra nueva desplaza a la más antigua.
* `apuntar` y `sacar` cuestan O(1). Ninguna operación pide memoria.
* Contiene `unsafe`. Cada bloque está justificado y las pruebas se ejecutan también con Miri:

```console
cargo +nightly miri test -p historial --lib
```
