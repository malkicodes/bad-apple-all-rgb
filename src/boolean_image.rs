use image::{Rgb, RgbImage};

use super::luminosity_slice;

#[derive(Debug, Clone)]
pub struct BooleanImage {
    size: (u32, u32),
    data: Vec<bool>,
}

impl BooleanImage {
    pub fn new(size: (u32, u32)) -> Self {
        Self {
            size,
            data: vec![false; (size.0 * size.1) as usize],
        }
    }

    pub fn size(&self) -> (u32, u32) {
        self.size
    }

    pub fn pixel_count(&self) -> u32 {
        self.size.0 * self.size.1
    }

    pub fn data(&self) -> &Vec<bool> {
        &self.data
    }

    pub fn i_to_xy(&self, i: usize) -> (u32, u32) {
        (i as u32 % self.size.0, i as u32 / self.size.0)
    }

    pub fn xy_to_i(&self, x: u32, y: u32) -> usize {
        (y * self.size.0 + x) as usize
    }

    pub fn get_pixel(&self, i: usize) -> bool {
        self.data[i]
    }

    pub fn get_pixelxy(&self, x: u32, y: u32) -> bool {
        self.get_pixel(self.xy_to_i(x, y))
    }

    pub fn set_pixel(&mut self, i: usize, v: bool) {
        self.data[i] = v;
    }

    pub fn set_pixelxy(&mut self, x: u32, y: u32, v: bool) {
        self.set_pixel(self.xy_to_i(x, y), v);
    }
}

impl From<RgbImage> for BooleanImage {
    fn from(value: RgbImage) -> Self {
        let mut output = Self::new((value.width(), value.height()));

        for (i, pixel) in value.pixels().enumerate() {
            output.set_pixel(i, luminosity_slice(pixel.0) >= 0.5);
        }

        output
    }
}

impl From<BooleanImage> for RgbImage {
    fn from(val: BooleanImage) -> Self {
        let mut output = RgbImage::new(val.size.0, val.size.1);

        for (i, v) in val.data().iter().enumerate() {
            if *v {
                let (x, y) = val.i_to_xy(i);
                output.put_pixel(x, y, Rgb([255, 255, 255]))
            }
        }

        output
    }
}
