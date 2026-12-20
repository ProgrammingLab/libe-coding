use std::{
    env,
    fs::{self, File},
    io::{self, Write},
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};

use backend::util_type::{FileSystem, RoomData, StreamerDir, StreamerFile};
use clap::{Parser, Subcommand};
use tokio::{process::Command, time::sleep};

mod observe;
mod websocket;
mod window;

use eframe::egui::{self, Pos2};
use std::sync::mpsc::{self, Receiver};

use std::sync::OnceLock;
use std::thread;
use std::time;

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

struct Mapping(String, String, String);

impl Drop for Mapping {
    fn drop(&mut self) {
        let _ = Command::new("subst").args([&self.0, "/D"]).status();
    }
}

const URL: &str = "libe.prolab.club"; // "127.0.0.1:3000";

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
            let _ = Command::new("subst")
                .args([&drive_str, "/D"])
                .output()
                .await;
            let status = Command::new("subst")
                .arg(&drive_str)
                .arg(env::current_dir()?)
                .status()
                .await?;
            if !status.success() {
                return Err(format!("{} を割り当てることができません", drive_str).into());
            }

            let mut cmd_task = tokio::spawn(
                Command::new("cmd")
                    .current_dir("V:\\")
                    .arg("/k")
                    .arg("cls")
                    .status(),
            );
            let client = reqwest::Client::new();
            let resp = client
                .post(format!("https://{}/api/create-room", URL))
                .send()
                .await?;
            let res: backend::util_type::Room =
                serde_json::from_str(&resp.text().await.unwrap()).unwrap();

            let mut files: Vec<FileSystem> = Vec::new();

            collect_entries(".", &mut files).unwrap();
            // println!("{:?}", files);
            let resp = client
                .post(format!("https://{}/api/{}/streamer/files", URL, res.code))
                .json(&RoomData { files })
                .header("X-Token", &res.token)
                .send()
                .await?;
            // println!("code:{}", res.code);

            enable_auto_save().unwrap();

            // let _mapping = Mapping(drive_str, res.code, res.token);
            // let start_task = tokio::spawn(start());
            let (notify_tx, notify_rx) = mpsc::channel();
            let mut observe_task = tokio::spawn(observe::observe(URL, res.clone(), notify_tx));

            let (tx, rx) = mpsc::channel();
            let win = window::Window {
                // show_notification: false,
                pass_number: res.code.clone(),
                notification_pos: Pos2 {
                    x: 1500.0,
                    y: 400.0,
                },
                rx: rx,
                msg: String::new(),
            };
            let ctx = Arc::new(OnceLock::<egui::Context>::new());
            let ctx_for_thread = Arc::clone(&ctx);

            // [TODO]: 通知が来ているときに募集ページ消すと、応答なしになってそう？
            thread::spawn(move || {
                for cmd in notify_rx {
                    let _ = tx.send(cmd);
                    if let Some(c) = ctx_for_thread.get() {
                        c.request_repaint();
                    }
                }
            });

            let _ = window::open(ctx, win);

            // let res = tokio::try_join!(cmd_task)?;

            // cmd_task.await??;
            // let res = tokio::try_join!(cmd_task, observe_task)?;
            // res.0?;

            tokio::select! {
                _ = (&mut cmd_task) => {
                    observe_task.abort();
                },
                _ = (&mut observe_task) => {
                    cmd_task.abort();
                }
            }
            let _ = client
                .post(format!(
                    "https://{}/api/{}/streamer/remove_room",
                    URL, res.code
                ))
                .header("X-Token", &res.token)
                .send()
                .await?;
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

fn enable_auto_save() -> Result<(), Box<dyn std::error::Error>> {
    let path = Path::new(".vscode/settings.json");
    let mut settings: serde_json::Map<String, serde_json::Value> = if path.exists() {
        serde_json::from_str(&fs::read_to_string(path)?)?
    } else {
        Default::default()
    };
    settings.insert("files.autoSave".into(), "afterDelay".into());
    settings.insert("files.autoSaveDelay".into(), 1000.into());

    fs::create_dir_all(".vscode")?;
    fs::write(path, serde_json::to_string_pretty(&settings)?)?;
    Ok(())
}

fn collect_entries<P: AsRef<Path>>(root: P, out: &mut Vec<FileSystem>) -> io::Result<()> {
    for entry in fs::read_dir(root)? {
        let entry = entry?;
        let path = entry.path();
        let file_type = entry.file_type()?;

        if observe::IGNORE.contains(&entry.file_name().to_string_lossy().as_ref()) {
            continue;
        }

        if file_type.is_file()
            && let Ok(content) = fs::read_to_string(&path)
        {
            out.push(FileSystem::File(StreamerFile {
                name: path.file_name().unwrap().to_str().unwrap().to_string(),
                content,
            }));
        }

        if file_type.is_dir() {
            let mut dd: Vec<FileSystem> = Vec::new();
            collect_entries(&path, &mut dd)?;
            let d = FileSystem::Dir(StreamerDir {
                name: path.file_name().unwrap().to_str().unwrap().to_string(),
                files: dd,
            });
            out.push(d);
        }
    }
    Ok(())
}

// 個々に動かしたいものを書く（ウィンドウ生成）
// async fn start() {}
