use raylib::prelude::*;

/// algoritmo de Bresenham
fn draw_line(image: &mut Image, x0: i32, y0: i32, x1: i32, y1: i32, color: Color) {
    let dx = (x1 - x0).abs();
    let dy = -(y1 - y0).abs();
    let sx: i32 = if x0 < x1 { 1 } else { -1 };
    let sy: i32 = if y0 < y1 { 1 } else { -1 };
    let mut err: i32 = dx + dy;

    let mut x0 = x0;
    let mut y0 = y0;

    while true {
        image.draw_pixel(
            x0, 
            y0, 
            color);

        if x0 == x1 && y0 == y1 {
            break;
        }

        let e2 = 2 * err;

        if e2 >= dy {
            err += dy;
            x0 += sx;
        }
        if e2 <= dx {
            err += dx;
            y0 += sy;
        }
    }
}

fn main() {
    let image_width = 900;
    let image_height = 400;

    let mut new_image = Image::gen_image_color(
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

    new_image.export_image(output_file_name);

    println!("Image saved successfully as '{}'!", output_file_name);
}