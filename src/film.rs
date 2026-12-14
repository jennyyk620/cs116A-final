use glam::Vec3;
use image::{Rgb, RgbImage};

pub type Color = Vec3;


pub struct Film {
    width: u32,
    height: u32,
    pixels:Vec<Color>,
}

impl Film{
    pub fn new(width:u32, height:u32) -> Self {
        Self {width, height, pixels:vec![Vec3::ZERO; (width * height) as usize],}
    }
    pub fn aspect(&self) -> f32 {
        self.width as f32 / self.height as f32
    }

    pub fn set_pixel(&mut self, x: u32, y: u32, color: Color) {
        let index = (y * self.width + x) as usize;
        self.pixels[index] = color;
    }

    pub fn get_pixel(&self, x: u32, y: u32) -> Color {
        let index = (y * self.width + x) as usize;
        self.pixels[index]
    }

    pub fn width(&self) -> u32 {
        self.width
    }

    pub fn height(&self) -> u32 {
        self.height
    }

    pub fn save(&self, path: &str){
        let mut image = RgbImage::new(self.width, self.height);
        let gamma = 1.0 / 2.2;

        for y in 0..self.height {
            for x in 0..self.width {
                let color = self.get_pixel(x, y);

                let r = (color.x.clamp(0.0, 1.0).powf(gamma) * 255.0) as u8;
                let g = (color.y.clamp(0.0, 1.0).powf(gamma) * 255.0) as u8;
                let b = (color.z.clamp(0.0, 1.0).powf(gamma) * 255.0) as u8;

                image.put_pixel(x, y, Rgb([r, g, b]));
            }
        }
        image.save(path).expect("Failed to save image");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::vec3;

    #[test]
    fn test_set_and_get_pixel() {
        let mut film = Film::new(10, 10);
        let red = vec3(1.0, 0.0, 0.0);

        film.set_pixel(3, 4, red);
        assert_eq!(film.get_pixel(3, 4), red);
    }

    #[test]
    fn film_has_correct_aspect_ratio() {
        let film = Film::new(1024, 768);

        let expected = 1024.0 / 768.0;

        assert!((film.aspect() - expected).abs() < 0.0001);
    }
}


