use raylib::prelude::*;

mod framebuffer;
mod line;
mod bmp;

use framebuffer::create_framebuffer;
use line::draw_line;
use bmp::export_image;

fn main() {
    let image_width = 900;
    let image_height = 400;

    let mut new_image = create_framebuffer(
        image_width, 
        image_height, 
        Color::BLUE);

    draw_line(
        &mut new_image, 
        40, 
        60, 
        160, 
        100, 
        Color::WHITE);

    let output_file_name = "my_first_line.png";

    export_image(&new_image, output_file_name);
}