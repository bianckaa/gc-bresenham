use raylib::prelude::*;

/// Exporta la imagen 
pub fn export_image(image: &Image, output_file_name: &str) {
    image.export_image(output_file_name);

    println!("Image saved successfully as '{}'!", output_file_name);
}