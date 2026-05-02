use sqlx::{Pool, Sqlite};
use std::fmt::Debug;
use std::sync::Arc;
use twilight_model::channel::Message;
use twilight_model::id::Id;
use twilight_model::id::marker::{MessageMarker, UserMarker};
use super::message::message::{get, insert, CachedMessage};

#[allow(async_fn_in_trait)]
pub trait Cacheable: Clone + Debug {
	async fn get_message(&self, id: Id<MessageMarker>) -> anyhow::Result<CachedMessage>;
	async fn cache_message(&self, message: impl Into<Message>) -> anyhow::Result<()>;
}

#[derive(Clone, Debug)]
pub struct CustomCache {
	db_pool: Arc<Pool<Sqlite>>
}

impl CustomCache {
	pub fn new(pool: Pool<Sqlite>) -> Self {
		let db_pool = Arc::new(pool);
		Self {
			db_pool
		}
	}
}

impl Cacheable for CustomCache {
	async fn get_message(&self, id: Id<MessageMarker>) -> anyhow::Result<CachedMessage> {
		get(&self.db_pool, id).await
	}

	async fn cache_message(&self, message: impl Into<Message>) -> anyhow::Result<()> {
		insert(&self.db_pool, message.into()).await?;
		Ok(())
	}
}

