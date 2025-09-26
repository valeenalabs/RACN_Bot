use crate::cache::CustomInMemoryCache;
use anyhow::{Result, bail};
use derive_more::{Deref, DerefMut};
use derive_new::new;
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
pub mod event;
pub mod game;
pub mod util;

#[derive(Clone)]
pub struct Bot {
    http: Arc<Client>,
    app_id: Id<ApplicationMarker>,
    pub cache: Arc<CustomInMemoryCache>,
    pub standby: Arc<Standby>,
}

impl Bot {
    pub async fn new(http: Client) -> Result<Arc<Self>> {
        let http = Arc::new(http);
        let app_id = http.current_user_application().await?.model().await?.id;
        let cache = Arc::new(CustomInMemoryCache::new());
        let standby = Arc::new(Standby::new());

        let bot = Arc::new(Self {
            http,
            app_id,
            cache,
            standby,
        });

        Ok(bot)
    }
}
