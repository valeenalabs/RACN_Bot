use super::message::message::{bulk_insert, get, insert, CachedMessage};
use sqlx::{Pool, Sqlite};
use std::fmt::Debug;
use std::sync::Arc;
use twilight_model::channel::Message;
use twilight_model::id::marker::MessageMarker;
use twilight_model::id::Id;

#[allow(async_fn_in_trait)]
pub trait Cacheable: Clone + Debug {
	async fn get_message(&self, id: Id<MessageMarker>) -> Option<CachedMessage>;
	async fn cache_message(&self, message: impl Into<Message>) -> anyhow::Result<()>;

	async fn bulk_cache_messages(&self, messages: Vec<Message>) -> anyhow::Result<()>;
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
	async fn get_message(&self, id: Id<MessageMarker>) -> Option<CachedMessage> {
		Option::from(get(&self.db_pool, id).await.unwrap())
	}

	async fn cache_message(&self, message: impl Into<Message>) -> anyhow::Result<()> {
		insert(&self.db_pool, message.into()).await?;
		Ok(())
	}
	
	async fn bulk_cache_messages(&self, messages: Vec<Message>) -> anyhow::Result<()> {
        bulk_insert(&self.db_pool, messages).await
    }
}

