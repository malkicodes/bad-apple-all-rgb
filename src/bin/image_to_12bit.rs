use std::{env, error::Error};

use bad_apple_all_rgb::{boolean_image::BooleanImage, dist_image::DistImage, palette};
use image::{ImageReader, RgbImage};

fn main() -> Result<(), Box<dyn Error>> {
    let filename = env::args().next_back().ok_or("no filename")?;
    let image: RgbImage = ImageReader::open(&filename)?.decode()?.into_rgb8();

    let boolean_image: BooleanImage = BooleanImage::from(image);
    let dist_image: DistImage = DistImage::from(boolean_image);

    let rank_data = dist_image.rank_data();
    let palette = palette::rgb_12bit();

    let mut new_image = RgbImage::new(dist_image.size.0, dist_image.size.1);

    for (i, pixel) in new_image.pixels_mut().enumerate() {
        pixel.0 = palette[rank_data[i]].0
    }

    new_image.save(format!("{filename}-12bit.png"))?;

    Ok(())
}
