use rhai::plugin::*;

#[export_module]
pub mod quad_wrapper {
    use macroquad::prelude as mp;
    use std::collections::HashSet;

    // begin option
    // end option

    // begin color
    pub const LIGHTGRAY: mp::Color = mp::LIGHTGRAY;
    pub const GRAY: mp::Color = mp::GRAY;
    pub const DARKGRAY: mp::Color = mp::DARKGRAY;
    pub const YELLOW: mp::Color = mp::YELLOW;
    pub const GOLD: mp::Color = mp::GOLD;
    pub const ORANGE: mp::Color = mp::ORANGE;
    pub const PINK: mp::Color = mp::PINK;
    pub const RED: mp::Color = mp::RED;
    pub const MAROON: mp::Color = mp::MAROON;
    pub const GREEN: mp::Color = mp::GREEN;
    pub const LIME: mp::Color = mp::LIME;
    pub const DARKGREEN: mp::Color = mp::DARKGREEN;
    pub const SKYBLUE: mp::Color = mp::SKYBLUE;
    pub const BLUE: mp::Color = mp::BLUE;
    pub const DARKBLUE: mp::Color = mp::DARKBLUE;
    pub const PURPLE: mp::Color = mp::PURPLE;
    pub const VIOLET: mp::Color = mp::VIOLET;
    pub const DARKPURPLE: mp::Color = mp::DARKPURPLE;
    pub const BEIGE: mp::Color = mp::BEIGE;
    pub const BROWN: mp::Color = mp::BROWN;
    pub const DARKBROWN: mp::Color = mp::DARKBROWN;
    pub const WHITE: mp::Color = mp::WHITE;
    pub const BLACK: mp::Color = mp::BLACK;
    pub const BLANK: mp::Color = mp::BLANK;
    pub const MAGENTA: mp::Color = mp::MAGENTA;

    pub fn new_color(r: f64, g: f64, b: f64, a: f64) -> mp::Color {
        mp::Color {
            r: r as f32,
            g: g as f32,
            b: b as f32,
            a: a as f32,
        }
    }

    pub fn hsl_to_rgb(h: f64, s: f64, l: f64) -> mp::Color {
        macroquad::color::hsl_to_rgb(h as f32, s as f32, l as f32)
    }
    // end color

    // begin input
    pub fn set_cursor_grab(grab: bool) {
        mp::set_cursor_grab(grab);
    }

    pub fn show_mouse(shown: bool) {
        mp::show_mouse(shown);
    }

    pub fn mouse_position() -> (f64, f64) {
        let (x, y) = mp::mouse_position();
        (x as f64, y as f64)
    }

    pub fn mouse_position_local() -> mp::Vec2 {
        mp::mouse_position_local()
    }

    pub fn mouse_delta_position() -> mp::Vec2 {
        mp::mouse_delta_position()
    }

    pub fn is_simulating_mouse_with_touch() -> bool {
        mp::is_simulating_mouse_with_touch()
    }

    pub fn simulate_mouse_with_touch(option: bool) {
        mp::simulate_mouse_with_touch(option);
    }

    pub fn touches() -> Vec<mp::Touch> {
        mp::touches()
    }

    pub fn touches_local() -> Vec<mp::Touch> {
        mp::touches_local()
    }

    pub fn mouse_wheel() -> (f64, f64) {
        let temp = mp::mouse_wheel();
        (temp.0 as f64, temp.1 as f64)
    }

    pub fn is_key_pressed(key_code: mp::KeyCode) -> bool {
        mp::is_key_pressed(key_code)
    }

    pub fn is_key_down(key_code: mp::KeyCode) -> bool {
        mp::is_key_down(key_code)
    }

    pub fn is_key_released(key_code: mp::KeyCode) -> bool {
        mp::is_key_released(key_code)
    }

    pub fn is_any_key_down() -> bool {
        mp::is_any_key_down()
    }

    pub fn get_char_pressed() -> char {
        mp::get_char_pressed().unwrap_or(char::MIN)
    }

    pub fn get_last_key_pressed() -> mp::KeyCode {
        mp::get_last_key_pressed().unwrap_or(mp::KeyCode::Unknown)
    }

    pub fn get_keys_pressed() -> HashSet<mp::KeyCode> {
        mp::get_keys_pressed()
    }

    pub fn get_keys_down() -> HashSet<mp::KeyCode> {
        mp::get_keys_down()
    }

    pub fn get_keys_released() -> HashSet<mp::KeyCode> {
        mp::get_keys_released()
    }

    pub fn clear_input_queue() {
        mp::clear_input_queue();
    }

    pub fn is_mouse_button_down(btn: mp::MouseButton) -> bool {
        mp::is_mouse_button_down(btn)
    }

    pub fn is_mouse_button_pressed(btn: mp::MouseButton) -> bool {
        mp::is_mouse_button_pressed(btn)
    }

    pub fn is_mouse_button_released(btn: mp::MouseButton) -> bool {
        mp::is_mouse_button_released(btn)
    }

    pub fn prevent_quit() {
        mp::prevent_quit();
    }

    pub fn is_quit_requested() -> bool {
        mp::is_quit_requested()
    }

    // pub fn get_dropped_files() -> Vec<mp::DroppedFile> {
    //     mp::get_dropped_files()
    // }

    pub fn register_input_subscriber() -> usize {
        macroquad::input::utils::register_input_subscriber()
    }

    // pub fn repeat_all_miniquad_input<T: mp::miniquad::EventHandler>(t: &mut T, subscriber: usize) {
    //     macroquad::input::utils::repeat_all_miniquad_input(t, subscriber);
    // }

    // end input

    // begin math
    pub const fn vec2(x: f64, y: f64) -> mp::Vec2 {
        mp::vec2(x as f32, y as f32)
    }

    pub const fn get_x_vec2(v: mp::Vec2) -> f64 {
        v.x as f64
    }

    pub const fn get_y_vec2(v: mp::Vec2) -> f64 {
        v.y as f64
    }
    // end math

    // begin rand

    pub fn srand(seed: u64) {
        mp::rand::srand(seed);
    }

    pub fn rand() -> i64 {
        mp::rand::rand() as i64
    }

    pub fn rand_regular() -> f64 {
        rand() as f64 / u32::MAX as f64
    }

    // end rand

    // begin shapes
    pub fn draw_triangle(v1: mp::Vec2, v2: mp::Vec2, v3: mp::Vec2, color: mp::Color) {
        mp::draw_triangle(v1, v2, v3, color);
    }

    pub fn draw_triangle_lines(
        v1: mp::Vec2,
        v2: mp::Vec2,
        v3: mp::Vec2,
        thickness: f64,
        color: mp::Color,
    ) {
        mp::draw_triangle_lines(v1, v2, v3, thickness as f32, color);
    }

    pub fn draw_rectangle(x: f64, y: f64, w: f64, h: f64, color: mp::Color) {
        mp::draw_rectangle(x as f32, y as f32, w as f32, h as f32, color);
    }

    pub fn draw_rectangle_lines(x: f64, y: f64, w: f64, h: f64, thickness: f64, color: mp::Color) {
        mp::draw_rectangle_lines(
            x as f32,
            y as f32,
            w as f32,
            h as f32,
            thickness as f32,
            color,
        );
    }

    pub fn draw_rectangle_lines_ex(
        x: f64,
        y: f64,
        w: f64,
        h: f64,
        thickness: f64,
        params: mp::DrawRectangleParams,
    ) {
        mp::draw_rectangle_lines_ex(
            x as f32,
            y as f32,
            w as f32,
            h as f32,
            thickness as f32,
            params,
        );
    }

    pub fn new_draw_reactangle_params(
        offset: mp::Vec2,
        rotation: f64,
        color: mp::Color,
    ) -> mp::DrawRectangleParams {
        mp::DrawRectangleParams {
            offset,
            rotation: rotation as f32,
            color,
        }
    }

    pub fn draw_rectangle_ex(x: f64, y: f64, w: f64, h: f64, params: mp::DrawRectangleParams) {
        mp::draw_rectangle_ex(x as f32, y as f32, w as f32, h as f32, params);
    }

    pub fn draw_hexagon(
        x: f64,
        y: f64,
        size: f64,
        border: f64,
        vertical: bool,
        border_color: mp::Color,
        fill_color: mp::Color,
    ) {
        mp::draw_hexagon(
            x as f32,
            y as f32,
            size as f32,
            border as f32,
            vertical,
            border_color,
            fill_color,
        );
    }

    pub fn draw_poly(x: f64, y: f64, sides: u8, radius: f64, rotation: f64, color: mp::Color) {
        mp::draw_poly(
            x as f32,
            y as f32,
            sides,
            radius as f32,
            rotation as f32,
            color,
        );
    }

    pub fn draw_poly_lines(
        x: f64,
        y: f64,
        sides: u8,
        radius: f64,
        rotation: f64,
        thickness: f64,
        color: mp::Color,
    ) {
        mp::draw_poly_lines(
            x as f32,
            y as f32,
            sides,
            radius as f32,
            rotation as f32,
            thickness as f32,
            color,
        );
    }

    pub fn draw_circle(x: f64, y: f64, r: f64, color: mp::Color) {
        mp::draw_circle(x as f32, y as f32, r as f32, color);
    }

    pub fn draw_circle_lines(x: f64, y: f64, r: f64, thickness: f64, color: mp::Color) {
        mp::draw_circle_lines(x as f32, y as f32, r as f32, thickness as f32, color);
    }

    pub fn draw_ellipse(x: f64, y: f64, w: f64, h: f64, rotation: f64, color: mp::Color) {
        mp::draw_ellipse(
            x as f32,
            y as f32,
            w as f32,
            h as f32,
            rotation as f32,
            color,
        );
    }

    pub fn draw_ellipse_lines(
        x: f64,
        y: f64,
        w: f64,
        h: f64,
        rotation: f64,
        thickness: f64,
        color: mp::Color,
    ) {
        mp::draw_ellipse_lines(
            x as f32,
            y as f32,
            w as f32,
            h as f32,
            rotation as f32,
            thickness as f32,
            color,
        );
    }

    pub fn draw_line(x1: f64, y1: f64, x2: f64, y2: f64, thickness: f64, color: mp::Color) {
        mp::draw_line(
            x1 as f32,
            y1 as f32,
            x2 as f32,
            y2 as f32,
            thickness as f32,
            color,
        );
    }

    #[allow(clippy::too_many_arguments)]
    pub fn draw_arc(
        x: f64,
        y: f64,
        sides: u8,
        radius: f64,
        rotation: f64,
        thickness: f64,
        arc: f64,
        color: mp::Color,
    ) {
        mp::draw_arc(
            x as f32,
            y as f32,
            sides,
            radius as f32,
            rotation as f32,
            thickness as f32,
            arc as f32,
            color,
        );
    }

    // end shapes

    // begin text
    pub fn font_ascii_character_list() -> Vec<char> {
        mp::Font::ascii_character_list()
    }

    pub fn font_latin_character_list() -> Vec<char> {
        mp::Font::latin_character_list()
    }

    // pub fn new_text_params<'a>(
    //     font: Option<&'a mp::Font>,
    //     font_size: u16,
    //     font_scale: f32,
    //     font_scale_aspect: f32,
    //     rotation: f32,
    //     color: mp::Color,
    // ) -> mp::TextParams {
    //     mp::TextParams {
    //         font,
    //         font_size,
    //         font_scale,
    //         font_scale_aspect,
    //         rotation  as f32 ,
    //         color,
    //     }
    // }

    pub fn draw_text(
        text: &str,
        x: f64,
        y: f64,
        font_size: f64,
        color: mp::Color,
    ) -> mp::TextDimensions {
        mp::draw_text(text, x as f32, y as f32, font_size as f32, color)
    }

    pub fn draw_text_ex(text: &str, x: f64, y: f64, params: mp::TextParams) -> mp::TextDimensions {
        mp::draw_text_ex(text, x as f32, y as f32, params)
    }

    // line_distance_factorを指定したくなければ負にする。
    pub fn draw_multiline_text(
        text: &str,
        x: f64,
        y: f64,
        font_size: f64,
        line_distance_factor: f64,
        color: mp::Color,
    ) -> mp::TextDimensions {
        mp::draw_multiline_text(
            text,
            x as f32,
            y as f32,
            font_size as f32,
            if line_distance_factor >= 0.0 {
                Some(line_distance_factor as f32)
            } else {
                None
            },
            color,
        )
    }

    // line_distance_factorを指定したくなければ負にする。
    pub fn draw_multiline_text_ex(
        text: &str,
        mut x: f64,
        mut y: f64,
        line_distance_factor: f64,
        params: mp::TextParams,
    ) -> mp::TextDimensions {
        let mut xf32 = x as f32;
        let mut yf32 = y as f32;

        let retval = mp::draw_multiline_text_ex(
            text,
            xf32,
            yf32,
            if line_distance_factor >= 0.0 {
                Some(line_distance_factor as f32)
            } else {
                None
            },
            params,
        );

        x = xf32 as f64;
        y = yf32 as f64;

        retval
    }

    pub fn get_text_center(
        text: &str,
        // font: Option<&mp::Font>, // フォントとか、ねーから！
        font_size: u16,
        font_scale: f64,
        rotation: f64,
    ) -> mp::Vec2 {
        mp::get_text_center(text, None, font_size, font_scale as f32, rotation as f32)
    }

    pub fn measure_text(
        text: &str,
        // font: Option<&mp::Font>, // フォントとか、ねーから！
        font_size: u16,
        font_scale: f64,
    ) -> mp::TextDimensions {
        mp::measure_text(text, None, font_size, font_scale as f32)
    }

    // line_distance_factorを指定したくなければ負にする。
    pub fn measure_multiline_text(
        text: &str,
        // font: Option<&mp::Font>, // フォントとか、ねーから！
        font_size: u16,
        font_scale: f64,
        line_distance_factor: f64,
    ) -> mp::TextDimensions {
        mp::measure_multiline_text(
            text,
            None,
            font_size,
            font_scale as f32,
            if line_distance_factor >= 0.0 {
                Some(line_distance_factor as f32)
            } else {
                None
            },
        )
    }

    pub fn wrap_text(
        text: &str,
        // font: Option<&mp::Font>, // フォントとか、ねーから！
        font_size: u16,
        font_scale: f64,
        maximum_line_length: f64,
    ) -> String {
        mp::wrap_text(
            text,
            None,
            font_size,
            font_scale as f32,
            maximum_line_length as f32,
        )
    }

    pub fn get_default_font() -> mp::Font {
        mp::get_default_font()
    }

    pub fn set_default_font(font: mp::Font) {
        mp::set_default_font(font);
    }

    pub fn camera_font_scale(world_font_size: f64) -> (i64, f64, f64) {
        let (font_size, font_scale, font_aspect) = mp::camera_font_scale(world_font_size as f32);
        (font_size as i64, font_scale as f64, font_aspect as f64)
    }
    // end text

    // begin time
    pub fn draw_fps() {
        mp::draw_fps();
    }

    pub fn get_fps() -> i64 {
        mp::get_fps() as i64
    }

    pub fn get_frame_time() -> f64 {
        mp::get_frame_time() as f64
    }

    pub fn get_time() -> f64 {
        mp::get_time()
    }
    // end time

    // begin window
    pub fn clear_background(color: mp::Color) {
        mp::clear_background(color);
    }

    pub fn screen_width() -> f64 {
        mp::screen_width() as f64
    }

    pub fn screen_height() -> f64 {
        mp::screen_height() as f64
    }

    pub fn screen_dpi_scale() -> f64 {
        mp::screen_dpi_scale() as f64
    }

    pub fn request_new_screen_size(width: f64, height: f64) {
        mp::request_new_screen_size(width as f32, height as f32);
    }

    pub fn set_fullscreen(fullscreen: bool) {
        mp::set_fullscreen(fullscreen);
    }
    // end window

    // pub fn draw_affine_parallelepiped(
    //     offset: mp::Vec3,
    //     e1: mp::Vec3,
    //     e2: mp::Vec3,
    //     e3: mp::Vec3,
    //     texture: Option<&mp::Texture2D>,
    //     color: mp::Color,
    // ) {
    //     mp::draw_affine_parallelepiped(offset, e1, e2, e3, texture, color);
    // }
}
