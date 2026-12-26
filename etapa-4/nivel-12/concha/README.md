# concha

Un intérprete de órdenes pequeño, con tuberías, redirecciones y tareas en segundo plano.

```text
programa argumento "argumento con espacios"
programa < entrada.txt | otro | otro > salida.txt
programa >> registro.txt
programa &
```

| Orden propia | Qué hace |
|---|---|
| `ir CARPETA` | Cambia de carpeta |
| `donde` | Muestra la carpeta actual |
| `tareas` | Lista lo que sigue en segundo plano |
| `esperar N` | Espera a la tarea N |
| `matar N` | Termina la tarea N |
| `salir [CÓDIGO]` | Termina |

Con un archivo o con la entrada redirigida ejecuta las líneas sin mostrar nada más. El código de salida es el de la última orden. No tiene variables ni comodines, y no llama a ningún otro intérprete.
