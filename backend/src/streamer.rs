use std::sync::Arc;

use crate::{
    State,
    util_type::{FileChange, FileSystem, Room, RoomData},
};
use axum::{
    Extension, Json,
    extract::Path,
    http::{HeaderMap, StatusCode},
};
use axum::{
    extract::{
        WebSocketUpgrade,
        ws::{Message, WebSocket},
    },
    response::IntoResponse,
};
use rand::{Rng, RngExt, rngs::StdRng};
use sha2::{Digest, Sha256};
use std::{collections::HashMap, sync::Mutex};

async fn check_token(
    headers: HeaderMap,
    code: String,
    state: Arc<State>,
) -> Result<(), StatusCode> {
    let token = headers.get("X-Token").and_then(|value| value.to_str().ok());
    match token {
        Some(t) => {
            let room = sqlx::query_as::<_, Room>("SELECT code, token FROM rooms WHERE code=?")
                .bind(code)
                .fetch_one(&state.db.pool)
                .await
                .unwrap();
            match room.token == t {
                true => Ok(()),
                false => Err(StatusCode::UNAUTHORIZED),
            }
        }
        _ => Err(StatusCode::UNAUTHORIZED),
    }
}

pub async fn post_files(
    headers: HeaderMap,
    Path(code): Path<String>,
    Extension(state): Extension<Arc<State>>,
    Json(files): Json<RoomData>,
) -> Result<(), StatusCode> {
    println!("wow");
    check_token(headers, code.clone(), Arc::clone(&state)).await?;

    println!("{:?}", files);

    state.room.lock().unwrap().insert(code.clone(), files);
    Ok(())
}

// pub async fn websocket_handler(
//     headers: HeaderMap,
//     Path(code): Path<String>,
//     Extension(state): Extension<Arc<State>>,
//     ws: WebSocketUpgrade,
// ) -> impl IntoResponse {
//     check_token(headers, code.clone(), Arc::clone(&state))
//         .await
//         .unwrap();

//     ws.on_upgrade(async move |mut socket| {
//         while let Some(msg) = socket.recv().await {
//             if let Ok(msg) = msg {
//                 if let Message::Text(text) = msg {
//                     // println!("Client sent: {}", text);
//                     let Ok(change) = serde_json::from_str::<FileChange>(text.as_str()) else {
//                         continue;
//                     };

//                     if let Some(f) = state
//                         .room
//                         .lock()
//                         .unwrap()
//                         .get_mut(&code)
//                         .unwrap()
//                         .get_mut(change.path)
//                     {
//                         match f {
//                             crate::util_type::FileSystem::Dir(streamer_dir) => unreachable!(),
//                             crate::util_type::FileSystem::File(streamer_file) => {
//                                 streamer_file.content = change.content
//                             }
//                         }
//                     }

//                     // socket
//                     //     .send(Message::Text(format!("You said: {}", text).into()))
//                     //     .await
//                     //     .unwrap();
//                 }
//             } else {
//                 println!("Client disconnected");
//                 return;
//             }
//         }
//     })
// }
pub async fn websocket_handler(
    headers: HeaderMap,
    Path(code): Path<String>,
    Extension(state): Extension<Arc<State>>,
    ws: WebSocketUpgrade,
) -> Result<impl IntoResponse, StatusCode> {
    check_token(headers, code.clone(), Arc::clone(&state)).await?;
    let tx = state.channel(&code);

    Ok(ws.on_upgrade(async move |mut socket| {
        while let Some(Ok(msg)) = socket.recv().await {
            let Message::Text(text) = msg else { continue };
            let Ok(change) = serde_json::from_str::<FileChange>(text.as_str()) else {
                continue;
            };

            let mut rooms = state.room.lock().unwrap();
            if let Some(FileSystem::File(file)) = rooms
                .get_mut(&code)
                .and_then(|room| room.get_mut(change.path.clone()))
            {
                file.content = change.content.clone();
                // 視聴者が 0 人だと Err になるが、問題ないので無視
                let _ = tx.send(change);
            }
        }
        println!("Client disconnected");
    }))
}

pub async fn remove_room(
    headers: HeaderMap,
    Path(code): Path<String>,
    Extension(state): Extension<Arc<State>>,
) -> Result<(), StatusCode> {
    check_token(headers, code.clone(), Arc::clone(&state)).await?;

    sqlx::query("DELETE FROM rooms WHERE code=?")
        .bind(&code)
        .execute(&state.db.pool)
        .await
        .unwrap();

    state.room.lock().unwrap().remove(&code).unwrap();
    Ok(())
}

// pub async fn handle_socket(mut socket: WebSocket) {
//     while let Some(msg) = socket.recv().await {
//         if let Ok(msg) = msg {
//             if let Message::Text(text) = msg {
//                 // println!("Client sent: {}", text);
//                 let Ok(change) = serde_json::from_str::<FileChange>(text.as_str()) else {
//                     continue;
//                 };

//                 // socket
//                 //     .send(Message::Text(format!("You said: {}", text).into()))
//                 //     .await
//                 //     .unwrap();
//             }
//         } else {
//             println!("Client disconnected");
//             return;
//         }
//     }
// }
