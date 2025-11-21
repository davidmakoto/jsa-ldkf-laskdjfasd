use serde::{Deserialize, Serialize};
use sqlx::PgPool;

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct Picture {
    pub id: i32,
    pub url: String,
    pub caption: Option<String>,
}

pub async fn get_pictures(pool: &PgPool) -> Result<Vec<Picture>, sqlx::Error> {
    let pictures = sqlx::query_as::<_, Picture>(
        "SELECT id, url, caption FROM pictures ORDER BY id"
    )
    .fetch_all(pool)
    .await?;

    Ok(pictures)
}
