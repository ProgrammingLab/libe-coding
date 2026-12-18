use macroquad::window::next_frame;
use macroquad::{color::Color, shapes::draw_circle};
use rhai::{Engine, EvalAltResult, exported_module};
use rhai::{FnPtr, plugin::*};
use std::cell::RefCell;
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

fn main() -> Result<(), Box<EvalAltResult>> {
    run("program.rhai".into())
}

// fn quad(context: NativeCallContext, title: &str, function: FnPtr){
//     macroquad::Window::new(title, async {
//         function.call_within_context::<Dynamic>(&context, ());
//     });
// }

fn run(path: PathBuf) -> Result<(), Box<EvalAltResult>> {
    let mut engine = Engine::new();
    let quad_module = exported_module!(quad_wrapper);

    // macroquadを無理やり使えるようにする
    let app: Rc<RefCell<Option<(String, FnPtr)>>> = Rc::default();
    let app1 = app.clone();
    engine.register_fn("quad", move |title: &str, function: FnPtr| {
        *app1.borrow_mut() = Some((title.to_string(), function))
    });
    engine.register_global_module(quad_module.into());

    let ast = engine.compile_file(path)?;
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
