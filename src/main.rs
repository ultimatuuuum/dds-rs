use clap::Parser;
use image::ImageFormat;
use image_dds::ImageFormat as DdsFormat;
use std::fs::File;
use std::io::{self, BufReader};
use std::path::PathBuf;

#[derive(Debug, Parser)]
#[command(name = "dds", version, about = "Convert .dds files to .png and vice versa", long_about = None)]
struct Args {
    /// Convert .dds to .png
    #[arg(long)]
    to_png: bool,

    /// Convert .png to .dds
    #[arg(long)]
    to_dds: bool,

    #[arg(short, long)]
    file: PathBuf,

    #[arg(short, long)]
    output: PathBuf,
}

fn main() {
    let args = Args::parse();

    if args.to_png {
        dds_to_png(&args.file, &args.output).unwrap();
    } else if args.to_dds {
        png_to_dds(&args.file, &args.output).unwrap();
    }
}

fn dds_to_png(input: &PathBuf, output: &PathBuf) -> io::Result<()> {
    println!(
        "Converting DDS to PNG: {} -> {}",
        input.display(),
        output.display()
    );

    let mut reader = BufReader::new(File::open(input)?);
    let dds = image_dds::ddsfile::Dds::read(&mut reader)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;

    // Decode DDS to RGBA8 image buffer
    let image = image_dds::image_from_dds(&dds, 0)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;

    // Save as PNG
    image
        .save_with_format(output, ImageFormat::Png)
        .map_err(|e| io::Error::new(io::ErrorKind::Other, e))?;

    println!("Success!");
    Ok(())
}

fn png_to_dds(input: &PathBuf, output: &PathBuf) -> io::Result<()> {
    println!(
        "Converting PNG to DDS: {} -> {}",
        input.display(),
        output.display()
    );

    let image = image::open(input)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?
        .to_rgba8();

    let surface = image_dds::SurfaceRgba8::from_image(&image);

    // 3. Encode to Compressed Surface (Raw Bytes)
    // This gives us a Surface<Vec<u8>> containing BC3 data, but NO FILE HEADERS yet.
    let compressed_surface = surface
        .encode(
            DdsFormat::BC3RgbaUnorm,
            image_dds::Quality::Normal,
            image_dds::Mipmaps::GeneratedAutomatic,
        )
        .map_err(|e| io::Error::new(io::ErrorKind::Other, e))?;

    // 4. Create a DDS Header & Write
    // image_dds has a specific helper to save this surface as a DDS file.
    // It's likely `save` or `write` is a method on the *Surface* itself in newer versions,
    // OR we need to convert it to a ddsfile::Dds manually.

    // CORRECT METHOD FOR image_dds 0.4+:
    // We explicitly convert the compressed surface to a ddsfile::Dds struct
    let dds_file = compressed_surface
        .to_dds()
        .map_err(|_| io::Error::new(io::ErrorKind::Other, "Failed to create DDS header"))?;

    // 5. Write the DDS file
    let mut writer = File::create(output)?;
    dds_file
        .write(&mut writer)
        .map_err(|e| io::Error::new(io::ErrorKind::Other, e))?;

    println!("Success!");
    Ok(())
}
