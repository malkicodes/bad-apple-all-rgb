use std::{env, error::Error, fs};

use bad_apple_all_rgb::boolean_image::BooleanImage;
use image::{ImageReader, RgbImage};

fn main() -> Result<(), Box<dyn Error>> {
    let sequence_path = env::args().next_back().ok_or("no filename")?;
    let sequence_path = sequence_path.trim_end_matches('/').to_owned();
    let sequence_files = fs::read_dir(&sequence_path)?;

    let output_path = format!("{sequence_path}-outputbandw",);
    let _ = fs::create_dir(&output_path);

    for dir_entry in sequence_files.filter_map(|x| x.ok()) {
        let filename = dir_entry.file_name().to_str().unwrap().to_owned();

        let image: RgbImage = ImageReader::open(format!("{sequence_path}/{filename}"))?
            .decode()?
            .into_rgb8();

        let boolean_image: BooleanImage = BooleanImage::from(image);

        let new_image = RgbImage::from(boolean_image);

        new_image.save(format!("{output_path}/{filename}"))?;
    }

    Ok(())
}
