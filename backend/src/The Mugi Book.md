# 概要
MugiはRhai言語上にmacroquadを接続し、いくつかの操作に制限をつけた言語です。

## 注意事項
- タプルはありません。

# Rhai Language Cheat Sheet

For AI agents writing or reviewing Rhai scripts. Rhai is JavaScript-like plus certain Rust-inspired syntax.
**Start from JavaScript, then apply the deltas below.**
Full reference: [_The Rhai Book_](https://rhai.rs/book/ref).

## JS → Rhai deltas (read first)

| JavaScript habit | Rhai reality |
| --- | --- |
| `{a: 1}` object literal | `#{a: 1}` (object map) |
| `null` / `undefined` | single value `()`; absent map key reads as `()` |
| truthiness (`if (x)`) | conditions must be `bool` |
| `===` / `==` coercion | only `==`; no coercion; `1` (`i64`) and `1.0` (`f64`) are distinct types |
| objects/arrays are references | **no references exist**: values are cloned on assign and on call; mutate via the variable path |
| `function f(){}` sees globals/outer scope | `fn` cannot see outer variables; closures `\|x\| ...` capture (shared) |
| `arr.length`, `.forEach`, `.includes` | `arr.len()`, `for` loop, `.contains()` |
| `console.log` | `print(x)` / `debug(x)` |
| `Math.floor(x)` | `x.floor()`; `PI()`; `x.sin()` etc. |
| `for (let i=0;i<n;i++)` | `for i in 0..n` (exclusive) / `0..=n` (inclusive) |
| `if (c) stmt` | `if c { ... }` braces mandatory, no parentheses |
| `return` required | last statement is always the value of the block (not just functions), with or without trailing `;` (different from Rust) |
| Blocks <> expressions | every block is an expression (the last statement is the value) |
| `throw`/`try`/`catch (e)` | same; `throw` takes any value |
| `class`, `async`, `await`, `new` | none; use maps + closures, or host-registered types |
| `import x from` | `import "name" as x; x::f()` |
| `'a'` is a string | `'a'` is a `char`; strings use `"..."` or `` `...${x}...` `` |
| `s.length`, UTF-16 indexing | `s.len()` counts chars; `s[i]` is a `char` (different from Rust where strings are UTF-8 encoded bytes) |
| `x = a ? b : c` | `x = if a { b } else { c }` |

When unsure whether a method exists, check the host's registered functions instead of guessing JS names.

## Values

```rhai
let count = 0;                  // mutable, dynamically typed
const LIMIT = 10;
let u;                          // ()
let items = [10, 20, 30,];      // trailing comma ok; items[-1] == 30
let opts = #{mode: "fast", "odd-key": true};
opts.mode = "safe";
opts["odd-key"];                // brackets for non-identifier keys
"mode" in opts;                 // key test
opts.timeout ?? 30;             // ?? defaults when left is ()
opts?.a?.b;                     // ?. short-circuits on ()
x = if a { b } else { c };      // if statement used as expression, similar to x = a ? b : c;
```

- Integer literals: decimal, `0b`, `0o`, `0x`, `_` separators. Default int is `i64`.
- Out-of-range array reads are errors. Unsupported operations are errors, not coercions.
- Blocks, `if`, `switch`, `while`, `loop`, `for` are expressions; `break value` yields from a loop.
- Mismatched non-numeric `==` is `false`; mixed numeric types may fail: convert with `to_int()`/`to_float()`.
- `&&`/`||` short-circuit; single `&`/`|` on booleans evaluate both sides.

## IMPORTANT: value semantics

```rhai
let a = [1, 2];
let b = a;                      // clone
b[0] = 99;                      // a unchanged
fn f(x) { x[0] = 99; }
f(a);                           // a unchanged

a[0] = 7;                       // edits a
let user = #{s: #{theme: "light"}};
user.s.theme = "dark";          // edits nested property in place
let s = user.s;                 // clones
```

- Rhai has no reference type: scripts cannot hold, pass, or return a reference to a value. The only
  in-place mutation is through a variable-rooted path or a method call on a receiver (`this`).
  To refer to data indirectly, pass an index, key, or ID and resolve it at the point of mutation.
- Property/index paths rooted at a variable mutate in place (built-in arrays, BLOBs, maps only).
  Custom-type getters and function results do not.
- **Prefer built-in types in scripts.** Arrays, maps and BLOBs edit in place; custom types are
  cloned and set back through getters/setters. Keep script data in arrays/maps and convert
  to/from custom types at the edge (host functions or `serde`).
- `take(x)` moves a value out (source becomes `()`); needs the standard package.
- Strings are immutable values; string operations return new strings.

## Control flow

```rhai
for item in items { if item == 20 { continue; } if item > 30 { break; } }
for (item, i) in items { }      // with index
let r = if ok { "go" } else { "wait" };   // omitted else yields ()
let n = 0; while n < 3 { n += 1; }
loop { break; }
```

`switch` exists (`switch x { 1 => ..., 2 | 3 => ..., _ => ... }`); see the reference for ranges and guards.

## Functions, closures, pointers

```rhai
fn add(a, b) { a + b }                  // global-level only, no nesting, no capture
let offset = 2;
let f = |n| n + offset;                 // closure: captures SHARED variables
f.call(3);                              // call closures/pointers with .call()
let g = add;                            // fn pointer (same as Fn("add"))
g.call(1, 2);
```

- Function pointers store only a name; they cannot name functions inside modules.
- Loop closures all see the same shared captured variable.
- Do not use a captured variable as both capture and `this` receiver (data-race error; deadlock under `sync`).

## `this` and methods

```rhai
fn increase(amount) { this += amount; }
let score = 10;
score.increase(5);                      // score == 15; plain increase(5) errors
fn int.double() { this * 2 }            // restrict receiver type (match type_of())
let c = #{v: 0, inc: || this.v += 1};   // closures in map props get `this`
c.inc();
```

## Strings

`"escaped"`, `` `interpolated ${x}, no escapes` ``, `#"raw \ string"#`, `'c'` (char).

## Modules and host dependence

`import "m" as m; m::f();` `export` marks items from a module script.

Built-ins depend on the host's registered packages and features (`no_index`, `no_object`,
`no_function`, `no_closure`, `no_module`, ...). If a built-in seems missing, check the embedding.

## Performance style

Calls and module lookups are not inlined or flattened: avoid deep module trees and trivial
wrapper functions; inline simple logic.

# Mugi

## 要素
`mp::*`はmacroquadの要素。型を表記するためRustの表記で書くが、実際に呼ぶのはRhaiからである。

### Color

```rust
const LIGHTGRAY: mp::Color
const GRAY: mp::Color
const DARKGRAY: mp::Color
const YELLOW: mp::Color
const GOLD: mp::Color
const ORANGE: mp::Color
const PINK: mp::Color
const RED: mp::Color
const MAROON: mp::Color
const GREEN: mp::Color
const LIME: mp::Color
const DARKGREEN: mp::Color
const SKYBLUE: mp::Color
const BLUE: mp::Color
const DARKBLUE: mp::Color
const PURPLE: mp::Color
const VIOLET: mp::Color
const DARKPURPLE: mp::Color
const BEIGE: mp::Color
const BROWN: mp::Color
const DARKBROWN: mp::Color
const WHITE: mp::Color
const BLACK: mp::Color
const BLANK: mp::Color
const MAGENTA: mp::Color
```

`fn new_color(r: f64, g: f64, b: f64, a: f64) -> mp::Color`
`fn hsl_to_rgb(h: f64, s: f64, l: f64) -> mp::Color`

### Input
`fn set_cursor_grab(grab: bool)`
`fn show_mouse(shown: bool)`
`fn mouse_position() -> (f64, f64)`
`fn mouse_position_local() -> mp::Vec2`
`fn mouse_delta_position() -> mp::Vec2`
`fn is_simulating_mouse_with_touch() -> bool`
`fn simulate_mouse_with_touch(option: bool)`
`fn touches() -> Vec<mp::Touch>`
`fn touches_local() -> Vec<mp::Touch>`
`fn mouse_wheel() -> (f64, f64)`
`fn is_key_pressed(key_code: mp::KeyCode) -> bool`
`fn is_key_down(key_code: mp::KeyCode) -> bool`
`fn is_key_released(key_code: mp::KeyCode) -> bool`
`fn is_any_key_down() -> bool`
`fn get_char_pressed() -> char`
`fn get_last_key_pressed() -> mp::KeyCode`
`fn get_keys_pressed() -> HashSet<mp::KeyCode>`
`fn get_keys_down() -> HashSet<mp::KeyCode>`
`fn get_keys_released() -> HashSet<mp::KeyCode>`
`fn clear_input_queue()`
`fn is_mouse_button_down(btn: mp::MouseButton) -> bool`
`fn is_mouse_button_pressed(btn: mp::MouseButton) -> bool`
`fn is_mouse_button_released(btn: mp::MouseButton) -> bool`
`fn prevent_quit()`
`fn is_quit_requested() -> bool`
`fn get_dropped_files() -> Vec<mp::DroppedFile>`
`fn register_input_subscriber() -> usize`
`fn repeat_all_miniquad_input<T: mp::miniquad::EventHandler>(t: &mut T, subscriber: usize)`

### Math
`const fn vec2(x: f64, y: f64) -> mp::Vec2`
`const fn get_x_vec2(v: mp::Vec2) -> f64`
`const fn get_y_vec2(v: mp::Vec2) -> f64`

### Rand
`fn srand(seed: u64)`
`fn rand() -> i64`
`fn rand_regular() -> f64`

### Shapes
`fn draw_triangle(v1: mp::Vec2, v2: mp::Vec2, v3: mp::Vec2, color: mp::Color)`
`fn draw_triangle_lines(v1: mp::Vec2, v2: mp::Vec2, v3: mp::Vec2, thickness: f64, color: mp::Color)`
`fn draw_rectangle(x: f64, y: f64, w: f64, h: f64, color: mp::Color)`
`fn draw_rectangle_lines(x: f64, y: f64, w: f64, h: f64, thickness: f64, color: mp::Color)`
`fn draw_rectangle_lines_ex(x: f64, y: f64, w: f64, h: f64, thickness: f64, params: mp::DrawRectangleParams)`
`fn new_draw_reactangle_params(offset: mp::Vec2, rotation: f64, color: mp::Color)`
`fn draw_rectangle_ex(x: f64, y: f64, w: f64, h: f64, params: mp::DrawRectangleParams)`
`fn draw_hexagon(x: f64, y: f64, size: f64, border: f64, vertical: bool, border_color: mp::Color, fill_color: mp::Color)`
`fn draw_poly(x: f64, y: f64, sides: u8, radius: f64, rotation: f64, color: mp::Color)`
`fn draw_poly_lines(x: f64, y: f64, sides: u8, radius: f64, rotation: f64, thickness: f64, color: mp::Color)`
`fn draw_circle(x: f64, y: f64, r: f64, color: mp::Color)`
`fn draw_circle_lines(x: f64, y: f64, r: f64, thickness: f64, color: mp::Color)`
`fn draw_ellipse(x: f64, y: f64, w: f64, h: f64, rotation: f64, color: mp::Color)`
`fn draw_ellipse_lines(x: f64, y: f64, w: f64, h: f64, rotation: f64, thickness: f64, color: mp::Color)`
`fn draw_line(x1: f64, y1: f64, x2: f64, y2: f64, thickness: f64, color: mp::Color)`
`fn draw_arc(x: f64, y: f64, sides: u8, radius: f64, rotation: f64, thickness: f64, arc: f64, color: mp::Color)`

### Text
`fn font_ascii_character_list() -> Vec<char>`
`fn font_latin_character_list() -> Vec<char>`
`fn draw_text(text: &str, x: f64, y: f64, font_size: f64, color: mp::Color) -> mp::TextDimensions`
`fn draw_text_ex(text: &str, x: f64, y: f64, params: mp::TextParams) -> mp::TextDimensions`
`fn draw_multiline_text(text: &str, x: f64, y: f64, font_size: f64, line_distance_factor: f64, color: mp::Color, ) -> mp::TextDimensions`
`fn draw_multiline_text_ex(text: &str, mut x: f64, mut y: f64, line_distance_factor: f64, params: mp::TextParams, ) -> mp::TextDimensions`
`fn get_text_center(text: &str, font_size: u16, font_scale: f64, rotation: f64, ) -> mp::Vec2`
`fn measure_text(text: &str, font_size: u16, font_scale: f64, ) -> mp::TextDimensions`
`fn measure_multiline_text(text: &str, font_size: u16, font_scale: f64, line_distance_factor: f64, ) -> mp::TextDimensions`
`fn wrap_text(text: &str, font_size: u16, font_scale: f64, maximum_line_length: f64, ) -> String`
`fn get_default_font() -> mp::Font`
`fn set_default_font(font: mp::Font)`
`fn camera_font_scale(world_font_size: f64) -> (i64, f64, f64)`

### Time
`fn draw_fps()`
`fn get_fps() -> i64`
`fn get_frame_time() -> f64`
`fn get_time() -> f64`

### Window
`fn clear_background(color: mp::Color)`
`fn screen_width() -> f64`
`fn screen_height() -> f64`
`fn screen_dpi_scale() -> f64`
`fn request_new_screen_size(width: f64, height: f64)`
`fn set_fullscreen(fullscreen: bool)`

### Enums
#### KeyCode

```rust
enum MouseButton {
    Left = 0,
    Middle = 1,
    Right = 2,
    Unknown = 255,
}
```

```rust
enum KeyCode {
    Space = 0x0020,
    Apostrophe = 0x0027,
    Comma = 0x002c,
    Minus = 0x002d,
    Period = 0x002e,
    Slash = 0x002f,
    Key0 = 0x0030,
    Key1 = 0x0031,
    Key2 = 0x0032,
    Key3 = 0x0033,
    Key4 = 0x0034,
    Key5 = 0x0035,
    Key6 = 0x0036,
    Key7 = 0x0037,
    Key8 = 0x0038,
    Key9 = 0x0039,
    Semicolon = 0x003b,
    Equal = 0x003d,
    A = 0x0041,
    B = 0x0042,
    C = 0x0043,
    D = 0x0044,
    E = 0x0045,
    F = 0x0046,
    G = 0x0047,
    H = 0x0048,
    I = 0x0049,
    J = 0x004a,
    K = 0x004b,
    L = 0x004c,
    M = 0x004d,
    N = 0x004e,
    O = 0x004f,
    P = 0x0050,
    Q = 0x0051,
    R = 0x0052,
    S = 0x0053,
    T = 0x0054,
    U = 0x0055,
    V = 0x0056,
    W = 0x0057,
    X = 0x0058,
    Y = 0x0059,
    Z = 0x005a,
    LeftBracket = 0x005b,
    Backslash = 0x005c,
    RightBracket = 0x005d,
    GraveAccent = 0x0060,
    World1 = 0x0100,
    World2 = 0x0101,
    Escape = 0xff1b,
    Enter = 0xff0d,
    Tab = 0xff09,
    Backspace = 0xff08,
    Insert = 0xff63,
    Delete = 0xffff,
    Right = 0xff53,
    Left = 0xff51,
    Down = 0xff54,
    Up = 0xff52,
    PageUp = 0xff55,
    PageDown = 0xff56,
    Home = 0xff50,
    End = 0xff57,
    CapsLock = 0xffe5,
    ScrollLock = 0xff14,
    NumLock = 0xff7f,
    PrintScreen = 0xfd1d,
    Pause = 0xff13,
    F1 = 0xffbe,
    F2 = 0xffbf,
    F3 = 0xffc0,
    F4 = 0xffc1,
    F5 = 0xffc2,
    F6 = 0xffc3,
    F7 = 0xffc4,
    F8 = 0xffc5,
    F9 = 0xffc6,
    F10 = 0xffc7,
    F11 = 0xffc8,
    F12 = 0xffc9,
    F13 = 0xffca,
    F14 = 0xffcb,
    F15 = 0xffcc,
    F16 = 0xffcd,
    F17 = 0xffce,
    F18 = 0xffcf,
    F19 = 0xffd0,
    F20 = 0xffd1,
    F21 = 0xffd2,
    F22 = 0xffd3,
    F23 = 0xffd4,
    F24 = 0xffd5,
    F25 = 0xffd6,
    Kp0 = 0xffb0,
    Kp1 = 0xffb1,
    Kp2 = 0xffb2,
    Kp3 = 0xffb3,
    Kp4 = 0xffb4,
    Kp5 = 0xffb5,
    Kp6 = 0xffb6,
    Kp7 = 0xffb7,
    Kp8 = 0xffb8,
    Kp9 = 0xffb9,
    KpDecimal = 0xffae,
    KpDivide = 0xffaf,
    KpMultiply = 0xffaa,
    KpSubtract = 0xffad,
    KpAdd = 0xffab,
    KpEnter = 0xff8d,
    KpEqual = 0xffbd,
    LeftShift = 0xffe1,
    LeftControl = 0xffe3,
    LeftAlt = 0xffe9,
    LeftSuper = 0xffeb,
    RightShift = 0xffe2,
    RightControl = 0xffe4,
    RightAlt = 0xffea,
    RightSuper = 0xffec,
    Menu = 0xff67,
    // Android back button
    Back = 0xff04,
    Unknown = 0x01ff,
}
```

## Example

```mugi
print("hello libe-coding!");

let flag_to_init = true;
let x = ();
let y = ();
let speed = 1000.0;

let v = vec2(10.0, 20.0);
print(get_x_vec2(v));
print(get_y_vec2(v));

game_loop("TITLE", || {
    // only first
    if flag_to_init {
        flag_to_init = false;
        x = screen_width() / 2;
        y = screen_height() / 2;
        set_fullscreen(true);
    }

    let dt = get_frame_time();

    if is_key_down(KeyCode::D) {
        x += speed * dt;
    }
    if is_key_down(KeyCode::A) {
        x -= speed * dt;
    }
    if is_key_down(KeyCode::S) {
        y += speed * dt;
    }
    if is_key_down(KeyCode::W) {
        y -= speed * dt;
    }

    clear_background(hsl_to_rgb(rand_regular(), 1.0, 0.1));

    draw_circle(x, y, 50.0, new_color( 1.0, 1.0, 1.0, 1.0));
});
```
