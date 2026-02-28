use std::{env, error::Error};

use bad_apple_all_rgb::boolean_image::BooleanImage;
use image::{ImageReader, RgbImage};

fn main() -> Result<(), Box<dyn Error>> {
    let filename = env::args().next_back().ok_or("no filename")?;
    let image: RgbImage = ImageReader::open(&filename)?.decode()?.into_rgb8();

    let boolean_image: BooleanImage = BooleanImage::from(image);

    let new_image = RgbImage::from(boolean_image);

    new_image.save(format!("{filename}-bandw.png"))?;

    Ok(())
}
