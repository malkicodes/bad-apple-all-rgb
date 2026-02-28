use std::{env, error::Error, fs, os::unix::ffi::OsStrExt};

use bad_apple_all_rgb::{boolean_image::BooleanImage, dist_image::DistImage, palette};
use image::{ImageReader, Rgb, RgbImage};

fn i_to_rgb_offset(x: u32) -> Rgb<u8> {
    Rgb([(x % 16) as u8, ((x >> 4) % 16) as u8, ((x >> 8) % 16) as u8])
}

fn main() -> Result<(), Box<dyn Error>> {
    let sequence_path = env::args().next_back().ok_or("no filename")?;
    let sequence_path = sequence_path.trim_end_matches('/').to_owned();
    let sequence_files = fs::read_dir(&sequence_path)?;

    let output_path = format!("{sequence_path}-output12bit",);
    let _ = fs::create_dir(&output_path);
    let mut output_files: Vec<fs::DirEntry> = sequence_files
        .filter_map(|x| {
            x.ok()
                .and_then(|x| x.file_name().as_bytes().ends_with(b".png").then_some(x))
        })
        .collect();

    if output_files.len() != 4096 {
        return Err("must have 4096 .png images of size 64x64".into());
    }

    output_files.sort_by_cached_key(|v| v.file_name());

    for dir_entry in output_files {
        let filename = dir_entry.file_name().to_str().unwrap().to_owned();
        let image_index: u32 = filename
            .split('.')
            .next()
            .expect("invalid image filename")
            .trim_start_matches('0')
            .parse::<u32>()
            .expect("invalid image filename")
            - 1;

        let image: RgbImage = ImageReader::open(format!("{sequence_path}/{filename}"))?
            .decode()?
            .into_rgb8();

        if image.width() != image.height() || image.width() != 64 {
            return Err("image size must be 2048".into());
        }

        let boolean_image: BooleanImage = BooleanImage::from(image);
        let dist_image: DistImage = DistImage::from(boolean_image);

        let rank_data = dist_image.rank_data();
        let palette = palette::rgb_12bit_offset(i_to_rgb_offset(image_index));

        let mut new_image = RgbImage::new(dist_image.size.0, dist_image.size.1);

        for (i, pixel) in new_image.pixels_mut().enumerate() {
            pixel.0 = palette[rank_data[i]].0
        }

        new_image.save(format!("{output_path}/{filename}"))?;

        println!("{image_index}")
    }

    Ok(())
}
