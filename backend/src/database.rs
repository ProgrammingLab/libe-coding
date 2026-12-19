use std::{str::FromStr, sync::Arc};

use axum::{Extension, extract::Path};
use serde::{Deserialize, Serialize};
use sqlx::{
    ConnectOptions, SqlitePool,
    prelude::FromRow,
    sqlite::{SqliteConnectOptions, SqlitePoolOptions},
    types::Json,
};

// / Database object encapsulating the connection pool and providing convenience functions.
pub struct Database {
    pub pool: SqlitePool,
}

impl Database {
    pub async fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let db_options = SqliteConnectOptions::from_str(":memory:")?
            .create_if_missing(true)
            .disable_statement_logging()
            .to_owned();

        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .min_connections(1)
            .idle_timeout(None)
            .max_lifetime(None)
            .connect_with(db_options)
            .await?;

        sqlx::query(
            "CREATE TABLE IF NOT EXISTS rooms (
                id INTEGER PRIMARY KEY,
                code TEXT UNIQUE NOT NULL,
                token TEXT NOT NULL
            );",
        )
        .execute(&pool)
        .await?;
        sqlx::query("CREATE UNIQUE INDEX idx_rooms_code ON rooms(code);")
            .execute(&pool)
            .await?;

        Ok(Self { pool })
    }
}

// async fn get_room(Path(code): Path<String>, Extension(db): Extension<Arc<Database>>) -> Json<Room> {
//     Json(
//         sqlx::query_as::<_, Room>("SELECT code, token_hash FROM rooms WHERE code=?")
//             .bind(code)
//             .fetch_one(&db.pool)
//             .await
//             .unwrap(),
//     )
// }

// async fn create_room(Extension(db): Extension<Arc<Database>>, Json(room): Json<Room>) {
//     sqlx::query("INSERT INTO rooms (code, token_hash) VALUES (?, ?);")
//         .bind(room.code)
//         .bind(room.token)
//         .execute(&db.pool)
//         .await
//         .unwrap();
// }

// async fn delete_room(Path(code): Path<String>, Extension(db): Extension<Arc<Database>>) {
//     sqlx::query("DELETE FROM rooms WHERE code=?")
//         .bind(code)
//         .execute(&db.pool)
//         .await
//         .unwrap();
// }
