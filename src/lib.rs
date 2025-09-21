use crate::util::user_ext::UserExt;
use crate::{cache::CustomInMemoryCache, rss::RssConfig};
use anyhow::{Result, bail};
use derive_new::new;
use rss::rss_scheduler::start_rss_scheduler;
use sqlx::{PgPool, Pool, Postgres};
use std::sync::Arc;
use tracing::{error, info};
use twilight_cache_inmemory::CacheableRole;
use twilight_http::request::guild::member::AddRoleToMember;
use twilight_http::response::marker::EmptyBody;
use twilight_http::{Client, Error, Response};
use twilight_model::guild::Guild;
use twilight_model::id::Id;
use twilight_model::id::marker::{ApplicationMarker, GuildMarker, RoleMarker, UserMarker};
use twilight_model::user;
use twilight_model::user::User;
use twilight_standby::Standby;

pub mod bookmark;
pub mod cache;
pub mod command;
pub mod drama;
pub mod entertainment;
pub mod event;
pub mod rss;
pub mod util;

#[derive(Debug, Clone)]
pub struct Bot {
    pub http: Arc<Client>,
    pub db_pool: PgPool,
    pub app_id: Id<ApplicationMarker>,
    pub rss_config: RssConfig,
    pub cache: Arc<CustomInMemoryCache>,
    pub standby: Arc<Standby>,
}

impl Bot {
    pub async fn new(http: Client, db_pool: Pool<Postgres>) -> Result<Arc<Self>> {
        let http = Arc::new(http);
        let app_id = http.current_user_application().await?.model().await?.id;
        let rss_config = RssConfig::load_rss_config();
        let cache = Arc::new(CustomInMemoryCache::new());
        let standby = Arc::new(Standby::new());

        let bot = Arc::new(Self {
            http,
            db_pool,
            app_id,
            rss_config,
            cache,
            standby,
        });

        Ok(bot)
    }
    pub async fn start_rss_scheduler(self: Arc<Self>) {
        start_rss_scheduler(self).await
    }
}

#[derive(new, Clone)]
pub struct BotGuild {
    pub bot: Arc<Bot>,
    pub guild_id: Id<GuildMarker>,
}

#[derive(new, Clone)]
pub struct BotGuildUser {
    pub ctx: BotGuild,
    pub guild_id: Id<GuildMarker>,
    pub user_id: Id<UserMarker>,
}

pub trait GuildMember {
    fn guild(self: Arc<Self>, guild_id: Id<GuildMarker>) -> BotGuild;
}

pub trait GuildOperations {
    fn user(self, user_id: Id<UserMarker>) -> BotGuildUser;
}

pub trait UserOperations {
    async fn get_roles_id(self) -> Result<Vec<Id<RoleMarker>>>;
    async fn get_roles_name(self) -> Result<Vec<String>>;
    async fn add_role(self, role: Id<RoleMarker>) -> Result<()>;
    async fn remove_role(self, role: Id<RoleMarker>) -> Result<()>;
}

impl GuildMember for Bot {
    fn guild(self: Arc<Self>, guild_id: Id<GuildMarker>) -> BotGuild {
        BotGuild::new(self, guild_id)
    }
}

impl GuildOperations for BotGuild {
    fn user(self, user_id: Id<UserMarker>) -> BotGuildUser {
        let guild_id = self.guild_id;
        BotGuildUser::new(self.clone(), guild_id, user_id)
    }
}

impl UserOperations for BotGuildUser {
    async fn get_roles_id(self) -> Result<Vec<Id<RoleMarker>>> {
        let roles = &self
            .ctx
            .bot
            .cache
            .member(self.guild_id, self.user_id)
            .unwrap()
            .roles;

        Ok(roles.to_owned())
    }

    async fn get_roles_name(self) -> Result<Vec<String>> {
        let roles_id = self.clone().get_roles_id().await?;
        let mut names = Vec::new();

        for role_id in roles_id {
            if let Some(role) = self.ctx.bot.clone().cache.role(role_id) {
                names.push(role.name.clone())
            }
        }

        Ok(names)
    }

    async fn add_role(self, role: Id<RoleMarker>) -> Result<()> {
        let operation = self
            .ctx
            .bot
            .http
            .add_guild_member_role(self.guild_id, self.user_id, role)
            .await;

        match operation {
            Ok(_) => {
                info!("Operation executed!");
                Ok(())
            }
            Err(e) => bail!("There was an error while executing the operation: {e}"),
        }
    }

    async fn remove_role(self, role: Id<RoleMarker>) -> Result<()> {
        let operation = self
            .ctx
            .bot
            .http
            .remove_guild_member_role(self.guild_id, self.user_id, role)
            .await;

        match operation {
            Ok(_) => {
                info!("Operation executed!");
                Ok(())
            }
            Err(e) => bail!("There was an error while executing the operation: {e}"),
        }
    }
}
