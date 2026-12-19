use mugi::{init, run};
use rhai::EvalAltResult;

fn main() -> Result<(), Box<EvalAltResult>> {
    init();
    run()
}
