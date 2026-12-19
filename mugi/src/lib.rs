use inquire::Text;
use macroquad::window::next_frame;
use macroquad::{color::Color, shapes::draw_circle};
use rhai::{Engine, EvalAltResult, exported_module};
use rhai::{FnPtr, plugin::*};
use serde::{Deserialize, Serialize};
use std::cell::RefCell;
use std::fs::File;
use std::io::{Read, Write};
use std::path::PathBuf;
use std::rc::Rc;

#[export_module]
mod quad_wrapper {
    use macroquad::{color::WHITE, text::draw_text, window::next_frame};
    use rhai::FnPtr;

    pub fn text(s: &str, x: f64, y: f64) {
        draw_text(s, x as f32, y as f32, 32.0, WHITE);
    }
}

#[derive(Serialize, Deserialize, Debug)]
pub struct Project {
    name: String,
    version: String,
    main: String,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct Setting {
    project: Project,
}

pub fn run() -> Result<(), Box<EvalAltResult>> {
    let Ok(mut file) = File::open("./mugi.toml") else {
        return Err("mugi.toml がありません。initしましたか？".into());
    };
    let mut contents = String::new();
    file.read_to_string(&mut contents).unwrap();
    let setting: Setting = toml::from_str(&contents).unwrap();

    let mut engine = Engine::new();
    let quad_module = exported_module!(quad_wrapper);

    // macroquadを無理やり使えるようにする
    let app: Rc<RefCell<Option<(String, FnPtr)>>> = Rc::default();
    let app1 = app.clone();
    engine.register_fn("game_loop", move |title: &str, function: FnPtr| {
        *app1.borrow_mut() = Some((title.to_string(), function))
    });
    engine.register_global_module(quad_module.into());

    let ast = engine.compile_file(setting.project.main.into())?;
    engine.run_ast(&ast)?;

    let Some((title, function)) = app.borrow_mut().take() else {
        return Ok(());
    };

    macroquad::Window::new(&title, async move {
        loop {
            function.call::<Dynamic>(&engine, &ast, ()).unwrap();
            next_frame().await;
        }
    });
    Ok(())
}

pub fn init() {
    println!("初期化します");
    let name = Text::new("what is project name?")
        .with_default("untitled")
        .prompt();
    let name = name.unwrap();
    //     let mut file = File::create("./mugi.toml").unwrap();
    //     file.write_all(
    //         &format!(
    //             r#"[project]
    // name = "{name}"
    // version = "0.1.0"
    // main = "src/main.mugi"
    // "#
    //         )
    //         .into_bytes(),
    //     )
    //     .unwrap();
    std::fs::write(
        "./mugi.toml",
        format!(
            r#"[project]
name = "{name}"
version = "0.1.0"
main = "src/main.mugi"
"#
        ),
    )
    .unwrap();
    std::fs::create_dir_all("./src").unwrap();
    std::fs::write("./src/main.mugi", r#"print("hello libe-coding!")"#).unwrap();
    // let mut file = File::create("./srsc/main.mugi").unwrap();
    // file.write_all(br#"print("hello libe-coding!")"#).unwrap();
}
