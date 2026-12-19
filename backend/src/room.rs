use std::sync::Arc;

use axum::{Extension, Json, http::StatusCode};
use rand::{Rng, RngExt, rngs::StdRng};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use sqlx::prelude::FromRow;

use crate::{State, util_type::Room};

pub async fn create_room(
    Extension(state): Extension<Arc<State>>,
) -> Result<Json<Room>, (StatusCode, String)> {
    let mut rng: StdRng = rand::make_rng();
    let code = rng.random_range::<u32, _>(0..1000000);
    let code = format!("{:06}", code);

    let mut token = [0u8; 32];
    rng.fill_bytes(&mut token);
    let token = token
        .iter()
        .map(|n| format!("{:02X}", n))
        .collect::<String>();

    sqlx::query("INSERT INTO rooms (code, Token) VALUES (?, ?);")
        .bind(&code)
        .bind(&token)
        .execute(&state.db.pool)
        .await
        .unwrap();

    // let token_hash = hasher
    Ok(Json(Room { code, token }))
}

#[test]
fn test_ss() {
    let mut rng: StdRng = rand::make_rng();
    let code = rng.random_range::<u32, _>(0..1000000);
    let code = format!("{:06}", code);

    let mut token = [0u8; 32];
    rng.fill_bytes(&mut token);
    let token = token
        .iter()
        .map(|n| format!("{:02X}", n))
        .collect::<String>();
    println!("{},{}", code, token)
}
