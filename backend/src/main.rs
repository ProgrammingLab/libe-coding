use axum::{
    Router,
    extract::{
        WebSocketUpgrade,
        ws::{Message, WebSocket},
    },
    http::HeaderValue,
    response::{Html, IntoResponse},
    routing::{any, get, post},
};
use dotenvy::dotenv;
use tower_http::cors::CorsLayer;

mod sse;
mod translate;
mod websocket;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenv().expect(".env file not found");

    let origins = ["http://localhost:5173".parse::<HeaderValue>().unwrap()];

    let app = Router::new()
        .route("/", get(handler))
        .route("/ws", any(websocket::websocket_handler))
        .route("/translate", post(translate::translator_handler))
        .route("/realtime", get(sse::sse_handler))
        .layer(CorsLayer::new().allow_origin(origins));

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
