use std::{
    io::Write,
    path::{Component, Path},
    sync::mpsc::Sender,
};

use backend::util_type::{Code, FileChange, Room};
use futures_util::{SinkExt, StreamExt};
use notify::{Event, EventKind, RecursiveMode, Watcher};
use tokio_tungstenite::{
    connect_async,
    tungstenite::{client::IntoClientRequest, protocol::Message},
};

use crate::window::AppCommand;

pub const IGNORE: [&str; 5] = [".git", "target", "node_modules", ".env", ".vscode"];

fn relative_parts(path: &Path, root: &Path) -> Option<Vec<String>> {
    let parts: Vec<String> = path
        .strip_prefix(root)
        .ok()?
        .components()
        .filter_map(|c| match c {
            Component::Normal(s) => Some(s.to_string_lossy().into_owned()),
            _ => None,
        })
        .collect();

    let ignored = parts.iter().any(|p| IGNORE.contains(&p.as_str()));
    (!parts.is_empty() && !ignored).then_some(parts)
}

fn save_super(dir: &Path, code: &str) -> std::io::Result<()> {
    for n in 1.. {
        match std::fs::File::create_new(dir.join(format!("{n:03}.mugi"))) {
            Ok(mut file) => return file.write_all(code.as_bytes()),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        }
    }
    unreachable!()
}

pub async fn observe(url: &str, room: Room, notify: Sender<AppCommand>) {
    let root = std::env::current_dir().unwrap();
    let super_dir = root.join("src/super");
    std::fs::create_dir_all(&super_dir).unwrap();

    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel::<notify::Result<Event>>();
    let mut watcher = notify::recommended_watcher(move |res| {
        let _ = tx.send(res);
    })
    .unwrap();
    watcher.watch(&root, RecursiveMode::Recursive).unwrap();

    let mut request = format!("wss://{}/api/{}/streamer/ws", url, room.code)
        .into_client_request()
        .expect("Invalid URL");
    request
        .headers_mut()
        .insert("X-Token", room.token.parse().expect("Invalid token"));

    let (ws_stream, _) = connect_async(request).await.expect("Failed to connect");
    let (mut write, mut read) = ws_stream.split();

    let mut send_task = tokio::spawn(async move {
        while let Some(res) = rx.recv().await {
            let Ok(event) = res else { continue };
            if matches!(event.kind, EventKind::Access(_) | EventKind::Remove(_)) {
                continue;
            }

            for path in &event.paths {
                let Some(parts) = relative_parts(path, &root) else {
                    continue;
                };
                let Ok(content) = std::fs::read_to_string(path) else {
                    continue;
                };

                let change = FileChange {
                    path: parts.join("/"),
                    content,
                };
                // println!("send: {:?}", change.path);

                let json = serde_json::to_string(&change).unwrap();
                if let Err(e) = write.send(Message::Text(json.into())).await {
                    eprintln!("送信失敗してんよ: {e}");
                    return;
                }
            }
        }
    });

    let mut recv_task = tokio::spawn(async move {
        while let Some(Ok(msg)) = read.next().await {
            let text = match msg {
                Message::Text(text) => text,
                Message::Close(_) => break,
                _ => continue,
            };
            let Ok(program) = serde_json::from_str::<Code>(text.as_str()) else {
                continue;
            };
            let text = match save_super(&super_dir, &program.code) {
                Ok(()) => program.code,
                Err(e) => format!("保存できませんでした、なぜ？: {e}"),
            };
            let _ = notify.send(AppCommand::PopUpNotification(format!("== SuperCharacterが届きました! [{}] ==\n", chrono::Local::now().format("%Y-%m-%d %H:%M:%S")) + text.as_str()));
        }
    });

    tokio::select! {
        _ = &mut send_task => recv_task.abort(),
        _ = &mut recv_task => send_task.abort(),
    }
}
