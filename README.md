# Conway: Nave Cometa

Simulación en tiempo real del **Juego de la Vida de Conway**, desarrollada en
Rust con Raylib. Cada celda del autómata es un píxel del framebuffer y toda
modificación del mundo se realiza mediante `Framebuffer::point`. El estado de una
celda se consulta con `Framebuffer::get_color`.

El escenario **Nave Cometa** agrega un emisor cuadrado rosado que rebota en los
cuatro bordes. La llama naranja siempre se dibuja en el lado contrario a su
dirección y la nave deja R-pentominos, acorns y gliders. Una vez depositadas, esas
células pasan a evolucionar con las reglas normales de Conway, creando una estela
caótica y persistente.

![Compilación y ejecución de Nave Cometa](demo.gif)

![Compilación y ejecución de Nave Cometa](demo2.gif)

## Características

- Autómata celular completo con reglas **B3/S23**.
- Mundo finito de 200 × 140 celdas.
- Ventana de 1000 × 700 píxeles con escalado de 5 × 5 por celda.
- Actualización independiente de la frecuencia de dibujo de la ventana.
- Nave cuadrada de 7 × 7 celdas con movimiento diagonal y rebotes.
- Escape orientado mediante el vector opuesto al movimiento.
- Diez lightweight spaceships y varias semillas clásicas en el estado inicial.
- Pausa, reinicio, velocidad variable y exportación de capturas PNG.
- Pruebas unitarias para el conteo de vecinos y el oscilador blinker.

## Requisitos y ejecución

Se necesita una instalación de Rust compatible con la edición 2024 y las
dependencias de sistema requeridas por Raylib.

```bash
cargo run --release
```

Para ejecutar las pruebas:

```bash
cargo test
```

Se recomienda `--release` porque una generación consulta y actualiza las 28,000
celdas de la cuadrícula.

## Controles

| Tecla | Acción |
|---|---|
| `Espacio` | Pausa o continúa la simulación. La ventana sigue respondiendo mientras está pausada. |
| `R` | Limpia el mundo, restaura todos los organismos y devuelve la nave a `(8, 8)`. |
| `S` | Guarda el framebuffer lógico actual en `conway.png`. |
| `+` | Aumenta la velocidad reduciendo los frames de espera entre generaciones. |
| `-` | Reduce la velocidad aumentando los frames de espera entre generaciones. |
| `Esc` | Cierra la ventana mediante el comportamiento predeterminado de Raylib. |

La ventana se dibuja a 60 FPS. Si `F` es el valor de
`frames_per_generation`, la velocidad aproximada es:

$$
\text{generaciones por segundo} = \frac{60}{F}
$$

El valor inicial es `F = 4`, equivalente a unas 15 generaciones por segundo.
Los controles permiten cambiarlo entre 1 y 30, es decir, entre 60 y 2
generaciones por segundo.

## Reglas de Conway

Cada celda tiene ocho vecinos: los píxeles horizontales, verticales y diagonales
que la rodean. Para una celda ubicada en $(x,y)$, el número de vecinos vivos es:

$$
N(x,y)=\sum_{\Delta y=-1}^{1}\sum_{\Delta x=-1}^{1}
S(x+\Delta x,y+\Delta y), \qquad (\Delta x,\Delta y)\neq(0,0)
$$

`S(x,y)` vale 1 cuando la celda está viva y 0 cuando está muerta. Las coordenadas
fuera del framebuffer también valen 0, por lo que el mundo tiene bordes finitos y
no se conecta de un extremo al otro.

El siguiente estado se calcula con:

$$
S_{t+1}(x,y)=
\begin{cases}
1, & N(x,y)=3 \\
1, & S_t(x,y)=1 \text{ y } N(x,y)=2 \\
0, & \text{en cualquier otro caso}
\end{cases}
$$

Esto representa las cuatro reglas:

1. Una célula viva con menos de dos vecinos muere por falta de población.
2. Una célula viva con dos o tres vecinos sobrevive.
3. Una célula viva con más de tres vecinos muere por sobrepoblación.
4. Una célula muerta con exactamente tres vecinos nace por reproducción.

En el código, estas condiciones se reducen a:

```rust
let lives_next = neighbours == 3 || (alive && neighbours == 2);
```

## Cálulas y colores

Los colores permiten distinguir visualmente los elementos sin modificar las
reglas del autómata:

| Color | Uso |
|---|---|
| Azul muy oscuro | Celda muerta y fondo. |
| Celeste | Célula viva y partículas de la estela. |
| Rosa | Cuerpo cuadrado de la nave. |
| Amarillo | Centro o cabina de la nave. |
| Naranja | Llama orientada de la nave. |

Para Conway, cualquier píxel cuyo color sea diferente de `DEAD_COLOR` se
considera vivo. Por ello, la nave y su llama entran al autómata en la siguiente
generación. Después de aplicar las reglas, todo sobreviviente se pinta celeste y
toda celda muerta se pinta con el color del fondo.

## Cálculo simultáneo de una generación

Modificar el framebuffer mientras todavía se cuentan vecinos produciría un
resultado incorrecto: algunas celdas usarían el turno anterior y otras el nuevo.
Para evitarlo, `render` trabaja en dos etapas:

1. Lee todos los colores con `get_color` y guarda el estado anterior en un vector
   booleano llamado `current`.
2. Calcula cada nuevo estado usando exclusivamente `current` y lo escribe mediante
   `point`.

Una coordenada bidimensional se convierte a la posición lineal del vector con:

$$
i = y \cdot W + x
$$

donde `W` es el ancho de la cuadrícula. Cada generación tiene complejidad
$O(W\cdot H)$ y utiliza $O(W\cdot H)$ memoria temporal. Como cada celda inspecciona
exactamente ocho posiciones, el costo por celda es constante.

El framebuffer solo se limpia al reiniciar con `R`. Durante la simulación, la
propia lógica pinta tanto los nacimientos como las muertes y conserva la evolución
entre frames.

## Movimiento y rebotes de la nave

`CometShip` almacena la esquina superior izquierda $(x,y)$, la dirección
$(d_x,d_y)$ y el número de generación. Inicialmente:

$$
(x,y)=(8,8), \qquad (d_x,d_y)=(1,1)
$$

La nave mide `SIZE = 7`. Por lo tanto, la esquina superior izquierda solo puede
estar dentro de:

$$
0\leq x\leq W-7, \qquad 0\leq y\leq H-7
$$

Antes de moverla se comprueba la siguiente posición. Si saldría horizontalmente,
se invierte $d_x$; si saldría verticalmente, se invierte $d_y$:

$$
d_x\leftarrow-d_x \quad\text{si}\quad x+d_x<0
\;\text{o}\;x+d_x>W-7
$$

$$
d_y\leftarrow-d_y \quad\text{si}\quad y+d_y<0
\;\text{o}\;y+d_y>H-7
$$

Finalmente se actualiza la posición:

$$
x\leftarrow x+d_x, \qquad y\leftarrow y+d_y
$$

Los ejes se comprueban por separado. Por eso la nave puede rebotar en un borde
horizontal, uno vertical o ambos simultáneamente si llega a una esquina.

## Orientación de la llama y la estela

El centro de la nave es:

$$
C=(x+\lfloor 7/2\rfloor,\;y+\lfloor 7/2\rfloor)
$$

Sea $V=(d_x,d_y)$ el vector de movimiento. La dirección trasera es $-V$ y un
vector perpendicular usado para dar grosor a la llama es:

$$
V_{\perp}=(-d_y,d_x)
$$

Cada píxel de la llama se obtiene con:

$$
P(d,a)=C-dV+aV_{\perp}
$$

Se usan distancias `d` de 4 a 6. En la primera distancia, `a` toma los valores
-1, 0 y 1 para formar una base de tres píxeles; en las otras distancias solamente
se usa 0. Cuando ocurre un rebote, el componente correspondiente de $V$ cambia de
signo antes de llamar a `draw`, así que el fuego cambia al nuevo lado trasero en
ese mismo turno.

El origen aproximado de las semillas se calcula siete posiciones detrás:

$$
E=C-7V
$$

Luego se limita con `clamp` para que el organismo completo permanezca dentro del
framebuffer. En cada generación se coloca un R-pentomino; además:

- Si `generation % 5 == 0`, se deposita un acorn.
- Si `generation % 9 == 0`, se deposita un glider.

Estas semillas son intervenciones de la nave. Después de depositarse no reciben
tratamiento especial: en los turnos posteriores sobreviven, nacen o mueren con
las mismas reglas B3/S23 que cualquier otra celda.

## Framebuffer y escalado

La simulación no usa directamente la resolución de la ventana. El framebuffer
lógico mide 200 × 140 y se estira a 1000 × 700 al presentar cada frame:

$$
\text{escala}_x=\frac{1000}{200}=5, \qquad
\text{escala}_y=\frac{700}{140}=5
$$

Por eso una celda se ve como un bloque de 5 × 5 píxeles de pantalla. La textura
se escala en `swap_buffers`; el algoritmo de Conway sigue trabajando con la
resolución pequeña.

`Framebuffer::point` valida los límites antes de llamar a `draw_pixel`, mientras
que `get_color` devuelve el color del fondo para coordenadas externas. Esto evita
accesos inválidos cuando una llama o patrón queda parcialmente fuera del mundo.

## Patrones incluidos

Los organismos se representan como arreglos de desplazamientos `(x, y)` respecto
a un origen. `place_pattern` recorre el arreglo y llama a `point` por cada celda.

- `LWSS`: spaceship ligero de nueve celdas. El estado inicial contiene diez.
- `R_PENTOMINO`: semilla caótica de cinco celdas.
- `ACORN`: methuselah de siete celdas y evolución prolongada.
- `GLIDER`: nave diagonal de cinco celdas.

El estado inicial distribuye estos organismos por buena parte de la pantalla. La
nave móvil continúa agregando semillas para que la estela crezca y cambie después
de cada rebote.

## Flujo de cada frame

```text
Entrada del teclado
        |
        v
¿Corresponde una nueva generación? ---- no ----> Presentar framebuffer
        |
       sí
        |
        v
Copiar estado anterior con get_color
        |
        v
Aplicar B3/S23 y pintar con point
        |
        v
Mover/rebotar la nave
        |
        v
Dibujar nave, llama y nuevas semillas
        |
        v
Escalar framebuffer y presentar en la ventana
```

El orden es importante: primero evoluciona el estado del turno anterior y luego
se dibuja la nueva posición de la nave. De ese modo, la huella que la nave dejó en
el frame anterior ya está bajo las reglas de Conway.

## Organización del código

```text
src/
├── main.rs          Bucle principal, controles y frecuencia de simulación.
├── framebuffer.rs   Lectura/escritura de píxeles, captura y presentación.
└── render.rs        Conway, patrones, nave, rebotes y escape.
```

### `src/main.rs`

- Inicializa una ventana Raylib de 1000 × 700.
- Crea el framebuffer lógico de 200 × 140.
- Procesa el teclado sin detener el renderizado.
- Decide cuándo calcular una generación usando `frames_per_generation`.
- Ejecuta `render`, mueve la nave y presenta el framebuffer.
- `reset_world` es el único lugar del flujo normal que limpia toda la imagen.

### `src/framebuffer.rs`

- `new`: crea la imagen en memoria.
- `set_background_color`: define el color de una celda muerta.
- `clear`: reconstruye la imagen con el color de fondo.
- `set_current_color`: selecciona el color que usará `point`.
- `point`: pinta una celda si sus coordenadas son válidas.
- `get_color`: consulta una celda y trata el exterior como fondo.
- `render_to_file`: exporta el framebuffer como PNG.
- `swap_buffers`: convierte la imagen en textura y la escala a la ventana.

### `src/render.rs`

- `render`: toma una copia del estado, aplica B3/S23 y pinta la generación.
- `index`: transforma coordenadas 2D en un índice lineal.
- `count_neighbours`: inspecciona las ocho posiciones alrededor de una celda.
- `seed_comet_ship`: carga los organismos iniciales.
- `CometShip::advance`: comprueba colisiones, invierte velocidades y mueve.
- `CometShip::draw`: deposita semillas y dibuja el cuadrado, cabina y llama.
- `place_pattern`: traslada las coordenadas locales de un organismo al mundo.

## Exportar el GIF de evidencia

La forma más sencilla es grabar la terminal y la ventana con OBS, Peek o el
grabador del sistema mientras se ejecuta:

```bash
cargo run --release
```

Si la grabación se guarda como `demo.mp4`, puede convertirse con FFmpeg:

```bash
ffmpeg -i demo.mp4 \
  -vf "fps=15,scale=800:-1:flags=lanczos,split[s0][s1];[s0]palettegen=max_colors=128[p];[s1][p]paletteuse=dither=bayer" \
  -loop 0 demo.gif
```

El archivo final debe llamarse `demo.gif` y estar junto a este README. Para la
entrega, conviene mostrar brevemente `cargo run --release` y luego entre 10 y 15
segundos de la simulación.
