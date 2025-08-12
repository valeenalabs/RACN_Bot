use reqwest::Client as ReqwestClient;
use sqlx::PgPool;
use std::{ops::Deref, sync::Arc};
use std::collections::HashMap;
use std::sync::LazyLock;
use tokio::sync::RwLock;
use twilight_cache_inmemory::DefaultInMemoryCache;
use twilight_http::Client as HttpClient;
use twilight_model::id::{marker::ApplicationMarker, Id};
use crate::config_manager::ConfigManager;

type ValidUrlsMap = Arc<RwLock<HashMap<u64, Vec<String>>>>;

pub const PREFIX: char = '~';

// Updated to use std::sync::LazyLock instead of deprecated once_cell
pub(crate) static VALID_URLS_MESSAGE: LazyLock<ValidUrlsMap> = LazyLock::new(|| Arc::new
	(RwLock::new(HashMap::new())));

#[derive(Clone)]
pub struct ContextRef {
	pub application_id: Id<ApplicationMarker>,
	pub db_pool: Arc<PgPool>,
	pub http: Arc<HttpClient>,
	pub cache: Arc<DefaultInMemoryCache>,
	pub rqc: ReqwestClient,
	pub config_manager: ConfigManager,
}

impl ContextRef {
	pub fn new(
		application_id: Id<ApplicationMarker>,
		db_pool: Arc<PgPool>,
		http: Arc<HttpClient>,
		cache: Arc<DefaultInMemoryCache>,
		rqc: ReqwestClient,
	) -> Self {
		let config_manager = ConfigManager::new(db_pool.clone());
		Self {
			application_id,
			db_pool,
			http,
			cache,
			rqc,
			config_manager,
		}
	}

	pub fn interaction(&self) -> twilight_http::client::InteractionClient<'_> {
		self.http.interaction(self.application_id)
	}
}

#[derive(Clone)]
pub struct Context(pub Arc<ContextRef>);

impl Context {
	pub(crate) fn new(
	application_id: Id<ApplicationMarker>,
	db_pool: Arc<PgPool>,
	http: Arc<HttpClient>,
	cache: Arc<DefaultInMemoryCache>,
	rqc: ReqwestClient
	) -> Self {
		Context(Arc::new(ContextRef::new(
			application_id,
			db_pool,
			http,
			cache,
			rqc
		)))
	}

	pub async fn store_valid_urls(&self, message_id: u64, urls: Vec<String>) {
		VALID_URLS_MESSAGE.write().await.insert(message_id, urls);
	}

	pub async fn get_valid_urls(&self, message_id: u64) -> Option<Vec<String>> {
		VALID_URLS_MESSAGE.read().await.get(&message_id).cloned()
	}

	pub async fn remove_valid_urls(&self, message_id: u64) {
		VALID_URLS_MESSAGE.write().await.remove(&message_id);
	}

	pub fn config_manager(&self) -> &ConfigManager {
		&self.0.config_manager
	}

}

impl Deref for Context {
	type Target = ContextRef;

	fn deref(&self) -> &Self::Target {
		&self.0
	}
}