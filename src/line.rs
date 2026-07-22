// line.rs

use crate::framebuffer::Framebuffer;
use raylib::prelude::*;

pub fn line(framebuffer: &mut Framebuffer, start: Vector2, end: Vector2) {
    let mut x0 = start.x.round() as i32;
    let mut y0 = start.y.round() as i32;
    let x1 = end.x.round() as i32;
    let y1 = end.y.round() as i32;

    let dx = (x1 - x0).abs();
    let dy = (y1 - y0).abs();

    let sx = if x0 < x1 { 1 } else { -1 };
    let sy = if y0 < y1 { 1 } else { -1 };

    let mut err = dx - dy;

    loop {
        // Asumiendo que Framebuffer tiene un método para pintar un píxel individual
        // por ejemplo, `point(x, y)` o `set_pixel(x, y)`.
        framebuffer.point(x0, y0);

        if x0 == x1 && y0 == y1 {
            break;
        }

        let e2 = 2 * err;
        if e2 > -dy {
            err -= dy;
            x0 += sx;
        }
        if e2 < dx {
            err += dx;
            y0 += sy;
        }
    }
}

pub fn draw_polygon(framebuffer: &mut Framebuffer, points: &[Vector2]) {
    if points.len() < 2 {
        return;
    }

    for i in 0..points.len() {
        let start = points[i];
        let end = points[(i + 1) % points.len()];
        line(framebuffer, start, end);
    }
}

pub fn fill_polygon(framebuffer: &mut Framebuffer, points: &[Vector2]) {
    if points.len() < 3 {
        return;
    }

    // 1. Find the y-bounds (ymin, ymax) of the polygon
    let mut ymin = points[0].y;
    let mut ymax = points[0].y;
    for pt in points.iter().skip(1) {
        if pt.y < ymin {
            ymin = pt.y;
        }
        if pt.y > ymax {
            ymax = pt.y;
        }
    }

    let ymin = ymin.round() as i32;
    let ymax = ymax.round() as i32;

    // 2. Iterate through each scanline from ymin to ymax
    for y in ymin..=ymax {
        let mut intersections = Vec::new();

        // 3. Find intersections of the scanline with polygon edges
        for i in 0..points.len() {
            let p1 = points[i];
            let p2 = points[(i + 1) % points.len()];

            let mut y1 = p1.y.round() as i32;
            let mut y2 = p2.y.round() as i32;
            let mut x1 = p1.x.round() as i32;
            let mut x2 = p2.x.round() as i32;

            // Ignore horizontal edges
            if y1 == y2 {
                continue;
            }

            // Ensure y1 < y2
            if y1 > y2 {
                std::mem::swap(&mut y1, &mut y2);
                std::mem::swap(&mut x1, &mut x2);
            }

            // Check if the scanline intersects the edge (using half-open interval [y1, y2))
            if y >= y1 && y < y2 {
                let x_intersection =
                    x1 as f32 + (y - y1) as f32 * (x2 - x1) as f32 / (y2 - y1) as f32;
                intersections.push(x_intersection.round() as i32);
            }
        }

        // 4. Sort the intersection points
        intersections.sort();

        // 5. Fill the span between pairs of intersections
        for chunk in intersections.chunks_exact(2) {
            let start_x = chunk[0];
            let end_x = chunk[1];
            for x in start_x..=end_x {
                framebuffer.point(x, y);
            }
        }
    }
}
