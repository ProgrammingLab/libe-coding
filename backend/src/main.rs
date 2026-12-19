use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};

use axum::{
    Extension, Router,
    extract::{
        DefaultBodyLimit, Request, WebSocketUpgrade,
        ws::{Message, WebSocket},
    },
    http::{HeaderMap, HeaderValue, StatusCode},
    middleware::{self, Next},
    response::{Html, IntoResponse, Response},
    routing::{any, get, post},
};
use dotenvy::dotenv;
use sqlx::SqlitePool;
use tokio::sync::{broadcast, mpsc};
use tower_http::cors::CorsLayer;

use crate::util_type::{Code, FileChange, RoomData};

mod database;
mod jev_question;
mod room;
mod sse;
mod streamer;
mod translate;
mod util_type;
mod viewer;
mod websocket;

struct State {
    pub db: database::Database,
    pub room: Arc<Mutex<HashMap<String, RoomData>>>,
    pub channels: Mutex<HashMap<String, broadcast::Sender<FileChange>>>,
    pub streamers: Mutex<HashMap<String, mpsc::Sender<Code>>>,
}

impl State {
    pub fn channel(&self, code: &str) -> broadcast::Sender<FileChange> {
        self.channels
            .lock()
            .unwrap()
            .entry(code.to_string())
            .or_insert_with(|| broadcast::channel(256).0)
            .clone()
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenv().expect(".env file not found");

    let origins = ["http://localhost:5173".parse::<HeaderValue>().unwrap()];
    let state = State {
        db: database::Database::new().await?,
        room: Arc::new(Mutex::new(HashMap::new())),
        channels: Mutex::new(HashMap::new()),
        streamers: Mutex::new(HashMap::new()),
    };

    // let app = Router::new()
    //     .route("/", get(handler))
    //     .route("/ws", any(websocket::websocket_handler))
    //     .route("/translate", post(translate::translator_handler))
    //     .route("/realtime", get(sse::sse_handler))
    //     .layer(CorsLayer::new().allow_origin(origins))
    //     .layer(Extension(Arc::new(state)));

    let streamer_routes = Router::new()
        .route("/api/{code}/streamer/files", post(streamer::post_files))
        .route("/api/{code}/streamer/ws", any(streamer::websocket_handler))
        .route(
            "/api/{code}/streamer/remove-room",
            post(streamer::remove_room),
        );
    // .layer(middleware::from_fn(token_middleware));

    let viewer_routes = Router::new()
        .route("/api/{code}/viewer/dir", get(viewer::get_dir))
        .route("/api/{code}/viewer/realtime", get(viewer::sse_handler))
        .route(
            "/api/{code}/viewer/translate",
            post(translate::translator_handler),
        )
        .route(
            "/api/{code}/viewer/super-characters",
            post(viewer::super_characters),
        );

    let app = Router::new()
        // .route("/{code}/streamer/files", post(streamer::post_files))
        .route("/api/create-room", post(room::create_room))
        // .route("/ws", any(websocket::websocket_handler))
        // .route("/translate", post(translate::translator_handler))
        // .route("/realtime", get(sse::sse_handler))
        .merge(streamer_routes)
        .merge(viewer_routes)
        .layer(
            CorsLayer::new()
                .allow_origin(origins)
                .allow_headers([axum::http::header::CONTENT_TYPE]),
        )
        .layer(Extension(Arc::new(state)))
        .layer(DefaultBodyLimit::max(50 * 1024 * 1024));

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();
    println!("listening on {}", listener.local_addr().unwrap());
    axum::serve(listener, app).await?;
    Ok(())
}

async fn handler() -> Html<&'static str> {
    Html("<h1>Hello, World!</h1>")
}

// async fn websocket_handler(ws: WebSocketUpgrade) -> impl IntoResponse {
//     ws.on_upgrade(handle_socket)
// }

// async fn handle_socket(mut socket: WebSocket) {
//     while let Some(msg) = socket.recv().await {
//         if let Ok(msg) = msg {
//             if let Message::Text(text) = msg {
//                 println!("Client sent: {}", text);
//                 socket
//                     .send(Message::Text(format!("You said: {}", text).into()))
//                     .await
//                     .unwrap();
//             }
//         } else {
//             println!("Client disconnected");
//             return;
//         }
//     }
// }
