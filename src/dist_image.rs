use image::{Rgb, RgbImage};

use crate::boolean_image::BooleanImage;

#[derive(Debug, Clone)]
pub struct DistImage {
    pub size: (u32, u32),
    pub data: Vec<f32>,
}

impl DistImage {
    pub fn new(size: (u32, u32)) -> Self {
        Self {
            size,
            data: vec![0.; (size.0 * size.1) as usize],
        }
    }

    pub fn size(&self) -> (u32, u32) {
        self.size
    }

    pub fn pixel_count(&self) -> u32 {
        self.size.0 * self.size.1
    }

    pub fn data(&self) -> &Vec<f32> {
        &self.data
    }

    pub fn i_to_xy(&self, i: usize) -> (u32, u32) {
        (i as u32 % self.size.0, i as u32 / self.size.0)
    }

    pub fn xy_to_i(&self, x: u32, y: u32) -> usize {
        (y * self.size.0 + x) as usize
    }

    pub fn get_pixel(&self, i: usize) -> f32 {
        self.data[i]
    }

    pub fn get_pixelxy(&self, x: u32, y: u32) -> f32 {
        self.get_pixel(self.xy_to_i(x, y))
    }

    pub fn set_pixel(&mut self, i: usize, v: f32) {
        self.data[i] = v;
    }

    pub fn set_pixelxy(&mut self, x: u32, y: u32, v: f32) {
        self.set_pixel(self.xy_to_i(x, y), v);
    }

    pub fn rank_data(&self) -> Vec<usize> {
        let mut data: Vec<_> = self
            .data()
            .iter()
            .enumerate()
            .map(|v| (v.0, *v.1))
            .collect();
        data.sort_by(|a, b| a.1.total_cmp(&b.1));

        let mut rank_data = vec![0; data.len()];

        for (rank, (i, _)) in data.iter().enumerate() {
            rank_data[*i] = rank;
        }

        rank_data
    }
}

impl From<BooleanImage> for DistImage {
    fn from(value: BooleanImage) -> Self {
        let mut output = Self::new(value.size());

        let boolean_data = value.data().clone();

        for (i, v) in boolean_data.iter().enumerate() {
            let alternate = !*v;
            let (x1, y1) = value.i_to_xy(i);
            let mut shortest_sq_dist = f32::MAX as u32;

            // Loop over all pixels to find closest different pixel
            for (j, v) in boolean_data.iter().enumerate() {
                if *v == alternate {
                    let (x2, y2) = value.i_to_xy(j);

                    let dx = x2.abs_diff(x1);
                    let dy = y2.abs_diff(y1);
                    let sq_dist = dx * dx + dy * dy;

                    if sq_dist < shortest_sq_dist {
                        shortest_sq_dist = sq_dist
                    }
                }
            }

            output.set_pixel(
                i,
                if *v {
                    (shortest_sq_dist as f32).recip()
                } else {
                    -(shortest_sq_dist as f32).recip()
                },
            );
        }

        output
    }
}

impl From<DistImage> for RgbImage {
    fn from(value: DistImage) -> Self {
        let mut output = Self::new(value.size.0, value.size.1);

        let pixel_count = value.pixel_count() as f32;

        for (i, rank) in value.rank_data().iter().enumerate() {
            let (x, y) = value.i_to_xy(i);
            let pixel = ((255 * rank) as f32 / pixel_count).round() as u8;
            output.put_pixel(x, y, Rgb([pixel, pixel, pixel]));
        }

        output
    }
}
