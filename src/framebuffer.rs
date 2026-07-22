use raylib::prelude::*;

pub struct Framebuffer {
    width: i32,
    height: i32,
    background_color: Color,
    current_color: Color,
    image: Image,
}

impl Framebuffer {
    pub fn new(width: i32, height: i32) -> Self {
        let background_color = Color::BLACK;
        let current_color = Color::WHITE;
        let image = Image::gen_image_color(width, height, background_color);
        Framebuffer {
            width,
            height,
            background_color,
            current_color,
            image,
        }
    }

    pub fn set_background_color(&mut self, color: Color) {
        self.background_color = color;
    }

    pub fn clear(&mut self) {
        self.image = Image::gen_image_color(self.width, self.height, self.background_color);
    }

    pub fn set_current_color(&mut self, color: Color) {
        self.current_color = color;
    }

    pub fn point(&mut self, x: i32, y: i32) {
        if x >= 0 && x < self.width && y >= 0 && y < self.height {
            self.image.draw_pixel(x, y, self.current_color);
        }
    }

    pub fn render_to_file(&self, filename: &str) {
        self.image.export_image(filename);
    }

    pub fn swap_buffers(&self, window: &mut RaylibHandle, raylib_thread: &RaylibThread) {
        if let Ok(texture) = window.load_texture_from_image(raylib_thread, &self.image) {
            let mut renderer = window.begin_drawing(raylib_thread);
            renderer.draw_texture(&texture, 0, 0, Color::WHITE);
        }
    }
}
