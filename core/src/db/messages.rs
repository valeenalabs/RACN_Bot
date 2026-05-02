use crate::cache::custom_cache::cached_message::CachedMessage;
use crate::Bot;
use std::sync::Arc;
use twilight_model::channel::Message;
use twilight_model::id::marker::MessageMarker;
use twilight_model::id::Id;

#[derive(sqlx::FromRow)]
pub struct CachedMessageRow {
    pub id: String,
	pub timestamp: i64,
	pub data: String,
}

impl From<CachedMessage> for CachedMessageRow {
	fn from(message: CachedMessage) -> Self {
		Self {
			id: message.id().get().to_string(),
			timestamp: message.timestamp.as_micros(),
			data: serde_json::to_string(&message).unwrap()
		}
	}
}

impl From<Message> for CachedMessageRow {
	fn from(message: Message) -> Self {
		Self {
			id: message.id.get().to_string(),
			timestamp: message.timestamp.as_micros(),
			data: serde_json::to_string(&message).unwrap()
		}
	}
}

pub async fn cache_message(bot: &Arc<Bot>, message: impl Into<CachedMessageRow>) -> anyhow::Result<
	()> {
    let mut conn = bot.db_pool.acquire().await?;
	let rows: CachedMessageRow = message.into();

    sqlx::query(
		"INSERT INTO messages (id, timestamp, data)
		VALUES (?, ?, ?)"
	)
	    .bind(rows.id)
	    .bind(rows.timestamp)
	    .bind(rows.data)
	    .execute(&mut *conn)
	    .await?;
    Ok(())
}

pub async fn get_message_by_id(
    bot: &Arc<Bot>,
    id: Id<MessageMarker>,
) -> anyhow::Result<CachedMessage> {
	let mut conn = bot.db_pool.acquire().await?;
	let result: CachedMessageRow = sqlx::query_as("SELECT * FROM messages WHERE id = ?")
		.bind(id.get().to_string())
		.fetch_one(&mut *conn)
		.await?;

	Ok(result.into())
}
