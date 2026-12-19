use inquire::Text;
use macroquad::input::{KeyCode, MouseButton};
use macroquad::window::next_frame;
use rhai::{Engine, EvalAltResult, exported_module};
use rhai::{FnPtr, plugin::*};
use serde::{Deserialize, Serialize};
use std::cell::RefCell;
use std::fs::File;
use std::io::Read;
use std::rc::Rc;
mod enm;
mod quad_wrapper;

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
    let quad_module = exported_module!(quad_wrapper::quad_wrapper);

    // macroquadを無理やり使えるようにする
    let app: Rc<RefCell<Option<(String, FnPtr)>>> = Rc::default();
    let app1 = app.clone();
    engine.register_fn("game_loop", move |title: &str, function: FnPtr| {
        *app1.borrow_mut() = Some((title.to_string(), function))
    });
    engine.register_global_module(quad_module.into());
    engine
        .register_type_with_name::<KeyCode>("KeyCode")
        .register_static_module("KeyCode", exported_module!(enm::key_code).into());
    engine
        .register_type_with_name::<MouseButton>("MouseButton")
        .register_static_module("MouseButton", exported_module!(enm::mouse_button).into());
    engine.set_max_operations(10000000);
    engine.set_max_string_size(1_000_000);
    engine.set_max_array_size(100_000);
    engine.set_max_map_size(100_000);
    register_super(&mut engine)?;

    let ast = engine.compile_file(setting.project.main.into())?;
    engine.run_ast(&ast)?;

    let Some((title, function)) = app.borrow_mut().take() else {
        return Ok(());
    };

    let mut last = String::new();
    macroquad::Window::new(&title, async move {
        loop {
            if let Err(e) = function.call::<Dynamic>(&engine, &ast, ()) {
                let e = e.to_string();
                if e != last {
                    eprintln!("runtime error: {e}");
                    last = e;
                }
            }
            next_frame().await;
        }
    });
    Ok(())
}

fn register_super(engine: &mut Engine) -> Result<(), Box<EvalAltResult>> {
    let mut paths: Vec<std::path::PathBuf> = std::fs::read_dir("./src/super")
        .into_iter()
        .flatten()
        .filter_map(|entry| Some(entry.ok()?.path()))
        .filter(|path| path.extension().is_some_and(|ext| ext == "mugi"))
        .collect();
    paths.sort();

    let mut all = rhai::AST::empty();
    for path in paths {
        match engine.compile_file(path.clone()) {
            Ok(ast) => all = all.merge(&ast.clone_functions_only()),
            Err(e) => eprintln!("{e}"),
        }
    }
    // マジで眠いです。
    let module = rhai::Module::eval_ast_as_new(rhai::Scope::new(), &all, engine)?;
    engine.register_static_module("sc", module.into());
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
