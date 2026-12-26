# registros

Resume un registro de peticiones web: cuántas ha recibido cada ruta, cuántas han fallado y cuánto tardó la peor.

```powershell
cargo build --release -p registros
.\target\release\registros generar 3000000 grande.txt
.\target\release\registros analizar grande.txt
.\target\release\registros analizar grande.txt sencilla
```

El resultado va a la salida normal y los tiempos a la de errores, así que se puede guardar uno sin el otro.

## Formato

`método ruta estado bytes microsegundos`, separados por **un** espacio. El estado va de 0 a 999. Los números solo llevan cifras y caben en 32 bits. Las líneas vacías se ignoran y las que no cumplen el formato se cuentan como ilegibles.

## Versiones

| Nombre | Idea |
|---|---|
| `sencilla` | La referencia. Define qué es correcto |
| `prestada` | No copia textos |
| `bytes` | Una pasada, búsqueda vectorial y tabla con resumen barato |
| `paralela` | La anterior, repartida entre los núcleos |

Todas dan el mismo resultado. `cargo test -p registros` lo comprueba con textos inventados y `cargo bench -p registros` mide la diferencia.
