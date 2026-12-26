# gastos

Apunta gastos desde la terminal y mira en qué se va el dinero.

```text
> gastos anadir 12,50 comida "Pan y leche" --fecha 2026-12-26
Apuntado con el número 1
> gastos resumen --mes 2026-12
comida            12,50 €
TOTAL             12,50 €
```

## Instalar

Necesitas Rust 1.95 o posterior. Desde esta carpeta:

```powershell
cargo install --path . --locked
```

## Usar

| Orden | Qué hace |
|---|---|
| `gastos anadir IMPORTE CATEGORÍA [NOTA] --fecha AAAA-MM-DD` | Apunta un gasto |
| `gastos lista [--mes AAAA-MM] [--categoria C]` | Muestra los gastos |
| `gastos resumen [--mes AAAA-MM] [--categoria C]` | Suma por categoría |
| `gastos borrar NÚMERO` | Borra un gasto |

`gastos --help` explica cada opción. Termina con 0 si va bien, 1 si algo falla y 2 si la orden está mal escrita.

## Dónde se guardan

En `gastos.json`, en la carpeta actual. Cámbialo con `--archivo` o con la variable de entorno `GASTOS_ARCHIVO`. El archivo se sustituye de una vez, así que un corte de luz no lo deja a medias. No está pensado para que dos programas escriban a la vez.

## Licencia

MIT o Apache-2.0, a tu elección.
