use crate::framebuffer::Framebuffer;
use raylib::prelude::Color;

pub const DEAD_COLOR: Color = Color::new(3, 8, 20, 255);
pub const ALIVE_COLOR: Color = Color::new(125, 249, 255, 255);
pub const SHIP_COLOR: Color = Color::new(255, 55, 150, 255);
const COCKPIT_COLOR: Color = Color::new(255, 235, 90, 255);
const EXHAUST_COLOR: Color = Color::new(255, 125, 45, 255);

/// Calcula y pinta una generación completa de Conway.
///
/// Primero guardamos el estado anterior en `current`; de esta forma, pintar una
/// celda nunca afecta el cálculo de sus vecinas durante el mismo turno.
pub fn render(framebuffer: &mut Framebuffer) {
    let width = framebuffer.width();
    let height = framebuffer.height();
    let mut current = vec![false; (width * height) as usize];

    for y in 0..height {
        for x in 0..width {
            // Los colores identifican nave, escape y partículas, pero todos los
            // píxeles que no sean fondo cuentan como una célula viva.
            current[index(x, y, width)] = framebuffer.get_color(x, y) != DEAD_COLOR;
        }
    }

    for y in 0..height {
        for x in 0..width {
            let neighbours = count_neighbours(&current, x, y, width, height);
            let alive = current[index(x, y, width)];
            let lives_next = neighbours == 3 || (alive && neighbours == 2);

            framebuffer.set_current_color(if lives_next { ALIVE_COLOR } else { DEAD_COLOR });
            framebuffer.point(x, y);
        }
    }
}

fn index(x: i32, y: i32, width: i32) -> usize {
    (y * width + x) as usize
}

fn count_neighbours(cells: &[bool], x: i32, y: i32, width: i32, height: i32) -> u8 {
    let mut count = 0;
    for dy in -1..=1 {
        for dx in -1..=1 {
            if dx == 0 && dy == 0 {
                continue;
            }
            let nx = x + dx;
            let ny = y + dy;
            if nx >= 0 && nx < width && ny >= 0 && ny < height && cells[index(nx, ny, width)] {
                count += 1;
            }
        }
    }
    count
}

/// Carga los organismos que esperan a la Nave Cometa en el campo.
pub fn seed_comet_ship(framebuffer: &mut Framebuffer) {
    framebuffer.set_current_color(ALIVE_COLOR);

    // Diez LWSS forman el casco/motores de la nave principal.
    for row in 0..5 {
        place_pattern(framebuffer, 12, 15 + row * 24, &LWSS);
        place_pattern(framebuffer, 25, 25 + row * 24, &LWSS);
    }

    // Núcleos de la estela. R-pentominos, acorns y gliders son organismos
    // clásicos; toda su evolución posterior obedece las mismas cuatro reglas.
    for (x, y) in [(48, 18), (72, 45), (96, 73), (122, 101), (148, 55)] {
        place_pattern(framebuffer, x, y, &R_PENTOMINO);
    }
    for (x, y) in [(57, 113), (92, 21), (132, 78)] {
        place_pattern(framebuffer, x, y, &ACORN);
    }
    for (x, y) in [(42, 36), (61, 67), (82, 98), (112, 40), (143, 112)] {
        place_pattern(framebuffer, x, y, &GLIDER);
    }
}

/// Nave cuadrada con posición y velocidad propias.
pub struct CometShip {
    x: i32,
    y: i32,
    dx: i32,
    dy: i32,
    generation: u64,
}

impl CometShip {
    const SIZE: i32 = 7;

    pub fn new() -> Self {
        Self {
            x: 8,
            y: 8,
            dx: 1,
            dy: 1,
            generation: 0,
        }
    }

    /// Avanza una celda y rebota cuando la siguiente posición tocaría un borde.
    pub fn advance(&mut self, framebuffer: &mut Framebuffer) {
        let max_x = framebuffer.width() - Self::SIZE;
        let max_y = framebuffer.height() - Self::SIZE;

        if self.x + self.dx < 0 || self.x + self.dx > max_x {
            self.dx = -self.dx;
        }
        if self.y + self.dy < 0 || self.y + self.dy > max_y {
            self.dy = -self.dy;
        }

        self.x += self.dx;
        self.y += self.dy;
        self.generation += 1;
        self.draw(framebuffer);
    }

    /// El escape se calcula restando la dirección a la posición. Por eso queda
    /// siempre detrás de la nave, incluso en el mismo turno de un rebote.
    pub fn draw(&self, framebuffer: &mut Framebuffer) {
        let center_x = self.x + Self::SIZE / 2;
        let center_y = self.y + Self::SIZE / 2;

        // Las semillas se mantienen dentro del mundo aunque la nave esté junto
        // a un borde. Se pintan celestes para no confundirlas con la llama.
        let seed_x = (center_x - self.dx * 7).clamp(0, framebuffer.width() - 7);
        let seed_y = (center_y - self.dy * 7).clamp(0, framebuffer.height() - 3);
        framebuffer.set_current_color(ALIVE_COLOR);
        place_pattern(framebuffer, seed_x, seed_y, &R_PENTOMINO);

        // Semillas adicionales hacen la estela más irregular y longeva.
        if self.generation % 5 == 0 {
            place_pattern(framebuffer, seed_x, seed_y, &ACORN);
        }
        if self.generation % 9 == 0 {
            place_pattern(framebuffer, seed_x, seed_y, &GLIDER);
        }

        framebuffer.set_current_color(SHIP_COLOR);
        for y in 0..Self::SIZE {
            for x in 0..Self::SIZE {
                framebuffer.point(self.x + x, self.y + y);
            }
        }

        // Una ventana central permite reconocer la orientación visual del bloque.
        framebuffer.set_current_color(COCKPIT_COLOR);
        framebuffer.point(self.x + Self::SIZE / 2, self.y + Self::SIZE / 2);

        // Llama compacta pegada a la esquina trasera. El vector perpendicular
        // le da grosor y todos los puntos pasan por `point`, que recorta bordes.
        // Al invertir dx o dy durante un rebote, esta llama cambia de lado en
        // el mismo frame.
        framebuffer.set_current_color(EXHAUST_COLOR);
        let perpendicular_x = -self.dy;
        let perpendicular_y = self.dx;
        for distance in (Self::SIZE / 2 + 1)..=(Self::SIZE / 2 + 3) {
            let flame_x = center_x - self.dx * distance;
            let flame_y = center_y - self.dy * distance;
            let half_width = if distance == Self::SIZE / 2 + 1 { 1 } else { 0 };
            for width in -half_width..=half_width {
                framebuffer.point(
                    flame_x + perpendicular_x * width,
                    flame_y + perpendicular_y * width,
                );
            }
        }
    }
}

fn place_pattern(
    framebuffer: &mut Framebuffer,
    origin_x: i32,
    origin_y: i32,
    pattern: &[(i32, i32)],
) {
    for &(x, y) in pattern {
        framebuffer.point(origin_x + x, origin_y + y);
    }
}

// Lightweight spaceship (LWSS), orientada horizontalmente.
const LWSS: [(i32, i32); 9] = [
    (1, 0),
    (4, 0),
    (0, 1),
    (0, 2),
    (4, 2),
    (0, 3),
    (1, 3),
    (2, 3),
    (3, 3),
];
const R_PENTOMINO: [(i32, i32); 5] = [(1, 0), (2, 0), (0, 1), (1, 1), (1, 2)];
const ACORN: [(i32, i32); 7] = [(1, 0), (3, 1), (0, 2), (1, 2), (4, 2), (5, 2), (6, 2)];
const GLIDER: [(i32, i32); 5] = [(1, 0), (2, 1), (0, 2), (1, 2), (2, 2)];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_all_eight_neighbours() {
        let cells = vec![true; 9];
        assert_eq!(count_neighbours(&cells, 1, 1, 3, 3), 8);
        assert_eq!(count_neighbours(&cells, 0, 0, 3, 3), 3);
    }

    #[test]
    fn blinker_oscillates() {
        let mut cells = vec![false; 25];
        cells[index(2, 1, 5)] = true;
        cells[index(2, 2, 5)] = true;
        cells[index(2, 3, 5)] = true;

        let born: Vec<_> = (0..5)
            .filter(|&x| count_neighbours(&cells, x, 2, 5, 5) == 3)
            .collect();
        assert_eq!(born, vec![1, 3]);
        assert_eq!(count_neighbours(&cells, 2, 2, 5, 5), 2);
    }
}
