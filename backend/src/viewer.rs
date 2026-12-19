use std::sync::Arc;

use crate::{
    State,
    util_type::{Code, FileChange, RoomData},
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
use jev_sdk::{Noul, Question, TypeSafeClient};
use openai_rust_sdk::{CreateResponseRequest, OpenAIClient};
use rand::{Rng, RngExt, rngs::StdRng};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{collections::HashMap, sync::Mutex};
use tokio_stream::{
    StreamExt,
    wrappers::{BroadcastStream, errors::BroadcastStreamRecvError},
};

use std::convert::Infallible;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime};

use axum::response::sse::{Event, KeepAlive, Sse};
use futures_util::{
    TryFutureExt,
    stream::{self, Stream},
};
use tokio_stream::StreamExt as _;

pub async fn get_dir(
    Path(code): Path<String>,
    Extension(state): Extension<Arc<State>>,
) -> Result<Json<RoomData>, StatusCode> {
    let res = state.room.lock().unwrap().get(&code).cloned();
    res.map(Json).ok_or(StatusCode::NOT_FOUND)
    // トンでも実装だけど時間がないのでまたあとで修正せよ TODO:
    // Ok(Json(res))
}

// pub async fn sse_handler() -> Sse<impl Stream<Item = Result<Event, Infallible>>> {
//     let stream =
//         stream::repeat_with(|| Event::default().data(format!("Hi! {:?}", SystemTime::now())))
//             .map(Ok)
//             .throttle(Duration::from_secs(1));

//     Sse::new(stream).keep_alive(
//         axum::response::sse::KeepAlive::new()
//             .interval(Duration::from_secs(1))
//             .text("keep-alive-text"),
//     )
// }
pub async fn sse_handler(
    Path(code): Path<String>,
    Extension(state): Extension<Arc<State>>,
) -> Result<Sse<impl Stream<Item = Result<Event, Infallible>>>, StatusCode> {
    if !state.room.lock().unwrap().contains_key(&code) {
        return Err(StatusCode::NOT_FOUND);
    }

    let rx = state.channel(&code).subscribe();
    let stream = BroadcastStream::new(rx).map(|result| {
        Ok(match result {
            Ok(change) => Event::default().event("change").json_data(change).unwrap(),
            Err(BroadcastStreamRecvError::Lagged(_)) => {
                Event::default().event("resync").data("lagged")
            }
        })
    });

    Ok(Sse::new(stream).keep_alive(KeepAlive::default()))
}

// pub async fn translator_handler(Path(code): Path<String>, Json(program): Json<Code>) {
//     let api_key =
//         std::env::var("TYPESAFE_API_KEY").expect("Set TYPESAFE_API_KEY environment variable");
//     let jev_client = TypeSafeClient::new(api_key).unwrap();
//     let api_key = std::env::var("OPENAI_API_KEY").expect("Set OPENAI_API_KEY environment variable");
//     let openai_client = OpenAIClient::new(api_key).unwrap();
//     {
//         let response = jev_client
//             .system_one(
//                 format!("lang: {}\ncode:\n{}", program.lang, program.code),
//                 [(
//                     "personal-information",
//                     Question::from(Noul::new("Does it contain personal information?")),
//                 )],
//             )
//             .await
//             .unwrap();

//         println!("{}", response.noul("personal-information").unwrap().noul);
//     }
//     {
//         let request = CreateResponseRequest::new_text(
//             "gpt-6.2-sol",
//             format!(
//                 "what's this code(lang: {}):\n{}",
//                 program.lang, program.code
//             ),
//         );
//         let response = openai_client.create_response_v2(&request).await.unwrap();

//         println!("{:?}", response.output[0].content[0].text);
//     }
// }

fn check_mugi(code: &str) -> Result<(), String> {
    let ast = rhai::Engine::new()
        .compile(code)
        .map_err(|e| format!("mugi syntax errror: {e}"))?;
    Ok(())
}

pub async fn super_characters(
    Path(code): Path<String>,
    Extension(state): Extension<Arc<State>>,
    Json(program): Json<Code>,
) -> Result<(), (StatusCode, String)> {
    check_mugi(&program.code).map_err(|e| (StatusCode::UNPROCESSABLE_ENTITY, e))?;
    crate::translate::check_jev(&program.lang, &program.code).await?;

    let offline = || {
        (
            StatusCode::NOT_FOUND,
            "配信者が接続していません".to_string(),
        )
    };
    let streamer = state.streamers.lock().unwrap().get(&code).cloned();
    let streamer = streamer.ok_or_else(offline)?;
    streamer.send(program).await.map_err(|_| offline())
}
