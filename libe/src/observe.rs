use std::{fs, path::Path, sync::mpsc};

use notify::{Event, RecursiveMode, Watcher};

use std::ops::ControlFlow;

use futures_util::{SinkExt, StreamExt};
use tokio_tungstenite::{
    connect_async,
    tungstenite::{
        Utf8Bytes,
        protocol::{CloseFrame, Message, frame::coding::CloseCode},
    },
};

const URL: &str = "ws://127.0.0.1:3000/ws";
const WHO: usize = 1;

// pub async fn connect() -> Result<(), Box<dyn std::error::Error>> {
//     Ok(())
// }

fn process_message(msg: Message, who: usize) -> ControlFlow<(), ()> {
    match msg {
        Message::Text(t) => {
            println!(">>> {who} got str: {t:?}");
        }
        Message::Binary(d) => {
            println!(">>> {who} got {} bytes: {d:?}", d.len());
        }
        Message::Close(c) => {
            if let Some(cf) = c {
                println!(
                    ">>> {who} got close with code {} and reason `{}`",
                    cf.code, cf.reason
                );
            } else {
                println!(">>> {who} somehow got close message without CloseFrame");
            }
            return ControlFlow::Break(());
        }

        Message::Pong(v) => {
            println!(">>> {who} got pong with {v:?}");
        }
        // Just as with axum server, the underlying tungstenite websocket library
        // will handle Ping for you automagically by replying with Pong and copying the
        // v according to spec. But if you need the contents of the pings you can see them here.
        Message::Ping(v) => {
            println!(">>> {who} got ping with {v:?}");
        }

        Message::Frame(_) => {
            unreachable!("This is never supposed to happen")
        }
    }
    ControlFlow::Continue(())
}

pub async fn observe() {
    let (tx, rx) = mpsc::channel::<notify::Result<Event>>();
    let mut watcher = notify::recommended_watcher(tx).unwrap();
    watcher
        .watch(Path::new("."), RecursiveMode::Recursive)
        .unwrap();

    let (ws_stream, _) = connect_async(URL).await.expect("Failed to connect");
    let (mut write, mut read) = ws_stream.split();
    write
        .send(Message::Text("hello".into()))
        .await
        .expect("うまくいかないね");

    let mut send_task = tokio::spawn(async move {
        for res in rx {
            match res {
                Ok(event) => {
                    let Ok(content) = fs::read_to_string(&event.paths[0]) else {
                        continue;
                    };
                    write.send(Message::Text(content.into())).await.unwrap();
                }
                Err(_e) => {}
            }
        }
    });

    let mut recv_task = tokio::spawn(async move {
        while let Some(Ok(msg)) = read.next().await {
            if process_message(msg, WHO).is_break() {
                break;
            }
        }
    });

    tokio::select! {
        _ = (&mut send_task) => {
            recv_task.abort();
        },
        _ = (&mut recv_task) => {
            send_task.abort();
        }
    }
}
