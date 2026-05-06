use crate::cache::custom_cache::message::message::CachedMessage;
use sqlx::{Pool, QueryBuilder, Sqlite};
use std::sync::Arc;
use twilight_model::channel::Message;
use twilight_model::id::Id;
use twilight_model::id::marker::MessageMarker;

#[derive(sqlx::FromRow)]
pub struct CachedMessageRow {
    pub id: String,
    pub timestamp: String,
    pub data: String,
}

impl From<CachedMessage> for CachedMessageRow {
    fn from(message: CachedMessage) -> Self {
        Self {
            id: message.id().get().to_string(),
            timestamp: message.timestamp.iso_8601().to_string(),
            data: serde_json::to_string(&message).unwrap(),
        }
    }
}

impl From<Message> for CachedMessageRow {
    fn from(message: Message) -> Self {
        Self {
            id: message.id.get().to_string(),
            timestamp: message.timestamp.iso_8601().to_string(),
            data: serde_json::to_string(&message).unwrap(),
        }
    }
}

impl From<&Message> for CachedMessageRow {
    fn from(message: &Message) -> Self {
        Self {
            id: message.id.to_string(),
            timestamp: message.timestamp.iso_8601().to_string(),
            data: serde_json::to_string(&message).unwrap(),
        }
    }
}

pub async fn cache_message(
    pool: &Arc<Pool<Sqlite>>,
    message: impl Into<CachedMessageRow>,
) -> anyhow::Result<()> {
    let mut conn = pool.acquire().await?;
    let rows: CachedMessageRow = message.into();

    sqlx::query(
        "INSERT OR IGNORE INTO messages (id, timestamp, data)
		VALUES (?, ?, ?)",
    )
    .bind(rows.id)
    .bind(rows.timestamp)
    .bind(rows.data)
    .execute(&mut *conn)
    .await?;
    Ok(())
}

pub async fn bulk_insert(pool: &Arc<Pool<Sqlite>>, messages: Vec<Message>) -> anyhow::Result<()> {
    let mut conn = pool.acquire().await?;
    let rows: Vec<CachedMessageRow> = messages
        .iter()
        .map(|m| m.into())
        .collect::<Vec<CachedMessageRow>>();

    let mut query_builder: QueryBuilder<Sqlite> =
        QueryBuilder::new("INSERT OR IGNORE INTO messages (id, timestamp, data) ");

    query_builder.push_values(rows, |mut b, r| {
        b.push_bind(r.id).push_bind(r.timestamp).push_bind(r.data);
    });

    query_builder.build().execute(&mut *conn).await?;

    Ok(())
}

pub async fn get_message_by_id(
    pool: &Arc<Pool<Sqlite>>,
    id: Id<MessageMarker>,
) -> anyhow::Result<Option<CachedMessage>> {
    let mut conn = pool.acquire().await?;
    let result: Option<CachedMessageRow> = sqlx::query_as("SELECT * FROM messages WHERE id = ?")
        .bind(id.get().to_string())
        .fetch_optional(&mut *conn)
        .await?;

    if let Some(r) = result {
        Ok(Option::from(CachedMessage::from(r)))
    } else {
        Ok(None)
    }
}
