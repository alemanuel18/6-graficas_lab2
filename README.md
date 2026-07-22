# Conway: Nave Cometa

Laboratorio de renderizado en tiempo real del **Juego de la Vida de Conway**,
implementado en Rust con Raylib. La simulación usa solamente `Framebuffer::point`
para modificar las celdas y `Framebuffer::get_color` para consultar la generación
anterior.

El patrón **Nave Cometa** muestra una nave cuadrada rosada que rebota en los cuatro
bordes de la pantalla. Su dirección se invierte con cada impacto y el escape se
calcula siempre hacia el lado opuesto al movimiento. La llama naranja permanece
pegada a la esquina trasera, mientras la nave deposita R-pentominos, acorns y
gliders celestes; al quedar atrás, esas células evolucionan
solamente con B3/S23 y forman una estela grande, caótica y persistente. La acompaña
además una flotilla inicial de diez lightweight spaceships.

## Ejecutar

Se necesita Rust y las dependencias de sistema de Raylib.

```bash
cargo run --release
```

La cuadrícula lógica es de 200×140 celdas y se escala a una ventana de 1000×700,
por lo que cada célula se distingue claramente.

## Controles

- `Espacio`: pausar o continuar.
- `R`: reiniciar el patrón Nave Cometa.
- `S`: guardar el estado actual como `conway.png`.
- `+`: aumentar la velocidad.
- `-`: reducir la velocidad.

## Evidencia

![Compilación y ejecución de Nave Cometa](demo.gif)

> Reemplazar `demo.gif` con la grabación final antes de entregar el repositorio.
> El GIF debe mostrar primero `cargo run --release` en una terminal y luego varios
> segundos de la simulación. Se puede grabar la región con Peek, OBS o el grabador
> de pantalla del sistema y exportarla con el nombre `demo.gif` en esta carpeta.
