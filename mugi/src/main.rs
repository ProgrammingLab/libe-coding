use inquire::Text;
use macroquad::window::next_frame;
use macroquad::{color::Color, shapes::draw_circle};
use mugi::{init, run};
use rhai::{Engine, EvalAltResult, exported_module};
use rhai::{FnPtr, plugin::*};
use serde::{Deserialize, Serialize};
use std::cell::RefCell;
use std::fs::File;
use std::io::{Read, Write};
use std::path::PathBuf;
use std::rc::Rc;

fn main() -> Result<(), Box<EvalAltResult>> {
    init();
    run()
}
