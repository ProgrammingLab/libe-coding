use rhai::plugin::*;

#[export_module]
pub mod quad_wrapper {
    use macroquad::prelude as mp;

    pub const WHITE: mp::Color = mp::WHITE;

    pub fn draw_text(text: &str, x: f32, y: f32, font_size: f32, color: mp::Color) {
        mp::draw_text(text, x, y, font_size, color);
    }

    pub fn draw_affine_parallelepiped(
        offset: mp::Vec3,
        e1: mp::Vec3,
        e2: mp::Vec3,
        e3: mp::Vec3,
        texture: Option<&mp::Texture2D>,
        color: mp::Color,
    ) {
        mp::draw_affine_parallelepiped(offset, e1, e2, e3, texture, color);
    }
}
