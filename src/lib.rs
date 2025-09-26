use crate::rss::RssManager;
use crate::rss::rss_scheduler::RssScheduler;
use crate::{cache::CustomInMemoryCache, rss::RssConfig};
use anyhow::{Result, bail};
use derive_new::new;
use rss::rss_scheduler::start_rss_scheduler;
use sqlx::{PgPool, Pool, Postgres};
use std::sync::Arc;
use std::thread;
#[allow(unused_imports)]
use tracing::{error, info};
use twilight_http::Client;
use twilight_model::id::Id;
use twilight_model::id::marker::{ApplicationMarker, GuildMarker, RoleMarker, UserMarker};
use twilight_model::user;
use twilight_standby::Standby;

pub mod bookmark;
pub mod cache;
pub mod command;
pub mod drama;
pub mod entertainment;
pub mod event;
pub mod game;
pub mod rss;
pub mod util;

#[derive(Debug, Clone)]
pub struct Bot {
    http: Arc<Client>,
    db_pool: PgPool,
    app_id: Id<ApplicationMarker>,
    rss_config: RssConfig,
    pub rss_manager: RssManager,
    pub cache: Arc<CustomInMemoryCache>,
    pub standby: Arc<Standby>,
}

impl Bot {
    pub async fn new(http: Client, db_pool: Pool<Postgres>) -> Result<Arc<Self>> {
        let http = Arc::new(http);
        let app_id = http.current_user_application().await?.model().await?.id;
        let rss_config = RssConfig::load_rss_config();
        let rss_manager = RssManager::new(db_pool.clone());
        let cache = Arc::new(CustomInMemoryCache::new());
        let standby = Arc::new(Standby::new());

        let bot = Arc::new(Self {
            http,
            db_pool,
            app_id,
            rss_config,
            rss_manager,
            cache,
            standby,
        });

        Ok(bot)
    }
}
