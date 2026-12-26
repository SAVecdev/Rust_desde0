# Itinerario A · Motores de bases de datos

[Libro](../../../README.md) · [Etapa 5](../../README.md) · [Todos los itinerarios](../README.md) · [Empezar el capítulo A1](01.md)

Llevas tiempo guardando cosas en bases de datos y confiando en ellas. Aquí construyes una. Partirás de lo más pequeño, **cómo guardar y recuperar un registro**, y acabarás con un motor que admite transacciones, sobrevive a cortes de luz y lo demuestra.

No usa ninguna biblioteca externa. Todo lo que hay se puede leer en una tarde.

## Qué necesitas saber al entrar

1. ¿Qué diferencia hay entre `write_all` y `sync_all` en un archivo?
2. ¿Por qué un `HashMap` no sirve para «todas las claves entre 10 y 50»?
3. ¿Qué hace `Arc<Mutex<T>>`?
4. ¿Qué devuelve `split_at_checked` si el corte se sale?

**Respuestas.** 1. `write_all` entrega los bytes al sistema y `sync_all` espera a que estén en el disco. 2. Porque no guarda orden. Para eso está `BTreeMap`. 3. Comparte un valor entre hilos y deja entrar de uno en uno. 4. `None`, sin pánico.

Si has fallado la 1 o la 3, los capítulos A3 y A5 te costarán más. Cada uno explica lo imprescindible en el momento de usarlo.

## Índice

- [A1. Del registro a la página](01.md) · ¿Cómo encuentro un dato en el disco?
- [A2. Árboles B y árboles LSM](02.md) · ¿Optimizo leer o escribir?
- [A3. Recuperación y transacciones](03.md) · ¿Qué pasa si se va la luz?
- [A4. Ejecutar una consulta](04.md) · ¿Quién elige el camino?
- [A5. Proyecto · Base de datos clave-valor](05.md) · ¿Puedo defender mis decisiones?

## Preparar el taller

```powershell
Set-Location X:\rust\etapa-5\nivel-15\a-bases-de-datos
$destino = Join-Path $HOME ("rust-15a-" + [guid]::NewGuid().ToString())
New-Item -ItemType Directory -Path $destino
Copy-Item -Path Cargo.toml,Cargo.lock,.gitignore,src,examples,tests -Destination $destino -Recurse
Set-Location -LiteralPath $destino
cargo test
```

Los fragmentos sueltos van en `examples\prueba.rs` y se ejecutan con `cargo run --quiet --example prueba`.

## Glosario del itinerario

| Término | En pocas palabras | Capítulo |
|---|---|---|
| Página | Trozo de tamaño fijo en que se divide el archivo | [A1](01.md) |
| Ficha o ranura | Número estable que apunta a un registro que puede moverse | [A1](01.md) |
| Página sucia | Cambiada en memoria y aún no escrita | [A1](01.md) |
| Árbol B+ | Índice muy ancho y muy bajo, con los datos en las hojas | [A2](02.md) |
| LSM | Memoria que se vuelca en tablas ordenadas que luego se mezclan | [A2](02.md) |
| Lápida | Marca de que una clave se borró | [A2](02.md) |
| Filtro de Bloom | Responde «seguro que no» o «puede que sí» | [A2](02.md) |
| Registro previo, WAL | Diario donde se apunta antes de hacer | [A3](03.md) |
| Punto de control | Guardar el estado para poder empezar un diario nuevo | [A3](03.md) |
| MVCC | Varias versiones de cada valor, para que nadie espere | [A3](03.md) |
| Sesgo de escritura | Dos decisiones correctas por separado que juntas rompen una regla | [A3](03.md) |
| Plan | Árbol de operaciones que resuelve una consulta | [A4](04.md) |

## Para seguir

* El libro *Database Internals*, de Alex Petrov, recorre estos mismos temas con mucho más detalle.
* *Designing Data-Intensive Applications*, de Martin Kleppmann, para el paso a varias máquinas.
* La documentación de SQLite explica su formato de archivo byte a byte y cómo prueba los cortes.
* En Rust, lee el código de `redb`, un árbol B+, y de `fjall`, un LSM. Reconocerás casi todas las piezas.

---

[Todos los itinerarios](../README.md) · [Empezar el capítulo A1](01.md)
