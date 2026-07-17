use raylib::prelude::*;

/// Crea framebuffer
pub fn create_framebuffer(width: i32, height: i32, background: Color) -> Image {
    Image::gen_image_color(
        width, 
        height, 
        background)
}