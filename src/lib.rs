pub const fn luminosity(r: u8, g: u8, b: u8) -> f32 {
    (0.2126 * r as f32 + 0.7152 * g as f32 + 0.0722 * b as f32) * const { 1. / 255. }
}

pub fn luminosity_slice(s: [u8; 3]) -> f32 {
    luminosity(s[0], s[1], s[2])
}

pub mod boolean_image;
pub mod dist_image;

pub mod palette {
    use image::Rgb;

    use crate::luminosity_slice;

    pub fn rgb_12bit_offset(offset: Rgb<u8>) -> Vec<Rgb<u8>> {
        let mut all_colors: Vec<_> = (0..2u32.pow(12))
            .map(|x| {
                Rgb([
                    (x % 16) as u8 * 16 + offset.0[0],
                    ((x / 16) % 16) as u8 * 16 + offset.0[1],
                    ((x / 256) % 16) as u8 * 16 + offset.0[2],
                ])
            })
            .collect();

        all_colors.sort_by(|a, b| luminosity_slice(a.0).total_cmp(&luminosity_slice(b.0)));

        all_colors
    }

    pub fn rgb_12bit() -> Vec<Rgb<u8>> {
        rgb_12bit_offset(Rgb([0, 0, 0]))
    }

    pub fn rgb() {}
}
