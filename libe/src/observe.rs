use std::path::{Component, Path};

use backend::util_type::{FileChange, Room};
use futures_util::{SinkExt, StreamExt};
use notify::{Event, EventKind, RecursiveMode, Watcher};
use tokio_tungstenite::{
    connect_async,
    tungstenite::{client::IntoClientRequest, protocol::Message},
};

const IGNORE: [&str; 4] = [".git", "target", "node_modules", ".env"];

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

pub async fn observe(url: &str, room: Room) {
    let root = std::env::current_dir().unwrap();

    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel::<notify::Result<Event>>();
    let mut watcher = notify::recommended_watcher(move |res| {
        let _ = tx.send(res);
    })
    .unwrap();
    watcher.watch(&root, RecursiveMode::Recursive).unwrap();

    let mut request = format!("ws://{}/{}/streamer/ws", url, room.code)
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
                println!("send: {:?}", change.path);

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
            if matches!(msg, Message::Close(_)) {
                break;
            }
        }
    });

    tokio::select! {
        _ = &mut send_task => recv_task.abort(),
        _ = &mut recv_task => send_task.abort(),
    }
}
