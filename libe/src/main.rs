use std::{
    env,
    fs::File,
    io::Write,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};

use clap::{Parser, Subcommand};
use tokio::process::Command;

mod websocket;
mod window;

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand, Debug, Clone)]
enum Commands {
    Start {
        #[arg(short, long, default_value = "V")]
        drive: char,
    },
    Init {},
    Run {},
}

struct Mapping(String);

impl Drop for Mapping {
    fn drop(&mut self) {
        let _ = Command::new("subst").args([&self.0, "/D"]).status();
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();
    match args.command {
        Commands::Start { drive } => {
            let running = Arc::new(AtomicBool::new(true));
            let r = running.clone();

            ctrlc::set_handler(move || {
                r.store(false, Ordering::SeqCst);
            })?;

            let drive_str = format!("{}:", drive);

            let status = Command::new("subst")
                .arg(&drive_str)
                .arg(env::current_dir()?)
                .status()
                .await?;
            if !status.success() {
                return Err(format!("{} を割り当てることができません", drive_str).into());
            }
            let _mapping = Mapping(drive_str);

            let cmd_task = tokio::spawn(
                Command::new("cmd")
                    .current_dir("V:\\")
                    // .arg("/k")
                    // .arg("cls")
                    .status(),
            );
            // let start_task = tokio::spawn(start());
            let _ = window::open();

            cmd_task.await?;
            // let res = tokio::try_join!(cmd_task)?;
            // res.0?;
        }
        Commands::Init {} => {
            mugi::init();
        }
        Commands::Run {} => {
            mugi::run().unwrap();
        }
    }

    Ok(())
}

// 個々に動かしたいものを書く（ウィンドウ生成）
async fn start() {}
