# La biblioteca, junta o separada

```powershell
cargo build -p servicios
```

## En un solo programa

```powershell
.\target\debug\biblioteca datos 127.0.0.1:7001
```

## En dos

En dos terminales distintas:

```powershell
.\target\debug\avisos avisos.jsonl 127.0.0.1:7002
.\target\debug\prestamos prestamos.jsonl 127.0.0.1:7001 127.0.0.1:7002
```

## Pedir

```powershell
.\target\debug\pedir 127.0.0.1:7001 alta 1
.\target\debug\pedir 127.0.0.1:7001 prestar 1 9780306406157
.\target\debug\pedir 127.0.0.1:7001 socio 1
.\target\debug\pedir 127.0.0.1:7001 avisos 1
```

Con dos programas, los avisos se piden al puerto 7002. Las órdenes son `alta`, `socio`, `prestar`, `renovar`, `devolver` y `avisos`.

## Lo que garantiza

* Un `vence` o un `ok` significa que el cambio está en el disco.
* Cada suceso produce su aviso una vez, aunque se corte cualquiera de los programas.
* `prestamos` funciona con `avisos` apagado. Los avisos llegan cuando vuelve.

## Lo que no hace

* No identifica a quien llama ni cifra nada. Escucha solo en `127.0.0.1`. **No lo abras a una red.**
* Los archivos crecen siempre: no hay resumen del diario.
* Un solo proceso de cada tipo por archivo. El segundo se niega a arrancar.
