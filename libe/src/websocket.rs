// use std::ops::ControlFlow;

// use futures_util::{SinkExt, StreamExt};
// use tokio_tungstenite::{
//     connect_async,
//     tungstenite::{
//         Utf8Bytes,
//         protocol::{CloseFrame, Message, frame::coding::CloseCode},
//     },
// };

// const URL: &str = "ws://127.0.0.1:3000/ws";
// const WHO: usize = 1;

// pub async fn connect() -> Result<(), Box<dyn std::error::Error>> {
//     let (ws_stream, _) = connect_async(URL).await.expect("Failed to connect");
//     let (mut write, mut read) = ws_stream.split();
//     write
//         .send(Message::Text("hello".into()))
//         .await
//         .expect("うまくいかないね");

//     let mut send_task = tokio::spawn(async move {
//         for i in 1..30 {
//             // In any websocket error, break loop.
//             if write
//                 .send(Message::Text(format!("Message number {i}...").into()))
//                 .await
//                 .is_err()
//             {
//                 //just as with server, if send fails there is nothing we can do but exit.
//                 return;
//             }

//             tokio::time::sleep(std::time::Duration::from_millis(300)).await;
//         }

//         // When we are done we may want our client to close connection cleanly.
//         println!("Sending close to {WHO}...");
//         if let Err(e) = write
//             .send(Message::Close(Some(CloseFrame {
//                 code: CloseCode::Normal,
//                 reason: Utf8Bytes::from_static("Goodbye"),
//             })))
//             .await
//         {
//             println!("Could not send Close due to {e:?}, probably it is ok?");
//         };
//     });

//     let mut recv_task = tokio::spawn(async move {
//         while let Some(Ok(msg)) = read.next().await {
//             // print message and break if instructed to do so
//             if process_message(msg, WHO).is_break() {
//                 break;
//             }
//         }
//     });

//     tokio::select! {
//         _ = (&mut send_task) => {
//             recv_task.abort();
//         },
//         _ = (&mut recv_task) => {
//             send_task.abort();
//         }
//     }
//     Ok(())
// }

// fn process_message(msg: Message, who: usize) -> ControlFlow<(), ()> {
//     match msg {
//         Message::Text(t) => {
//             println!(">>> {who} got str: {t:?}");
//         }
//         Message::Binary(d) => {
//             println!(">>> {who} got {} bytes: {d:?}", d.len());
//         }
//         Message::Close(c) => {
//             if let Some(cf) = c {
//                 println!(
//                     ">>> {who} got close with code {} and reason `{}`",
//                     cf.code, cf.reason
//                 );
//             } else {
//                 println!(">>> {who} somehow got close message without CloseFrame");
//             }
//             return ControlFlow::Break(());
//         }

//         Message::Pong(v) => {
//             println!(">>> {who} got pong with {v:?}");
//         }
//         // Just as with axum server, the underlying tungstenite websocket library
//         // will handle Ping for you automagically by replying with Pong and copying the
//         // v according to spec. But if you need the contents of the pings you can see them here.
//         Message::Ping(v) => {
//             println!(">>> {who} got ping with {v:?}");
//         }

//         Message::Frame(_) => {
//             unreachable!("This is never supposed to happen")
//         }
//     }
//     ControlFlow::Continue(())
// }

// #[tokio::test]
// async fn test_websocket() {
//     connect().await.unwrap();
// }
