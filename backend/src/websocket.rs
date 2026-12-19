use axum::{
    extract::{
        WebSocketUpgrade,
        ws::{Message, WebSocket},
    },
    response::IntoResponse,
};

pub async fn websocket_handler(ws: WebSocketUpgrade) -> impl IntoResponse {
    ws.on_upgrade(handle_socket)
}

pub async fn handle_socket(mut socket: WebSocket) {
    while let Some(msg) = socket.recv().await {
        if let Ok(msg) = msg {
            if let Message::Text(text) = msg {
                println!("Client sent: {}", text);
                socket
                    .send(Message::Text(format!("You said: {}", text).into()))
                    .await
                    .unwrap();
            }
        } else {
            println!("Client disconnected");
            return;
        }
    }
}
