use crate::cache::CustomInMemoryCache;
use anyhow::{Context, Error, Result, anyhow, bail};
use confique::Config;
use std::sync::Arc;
use strum::{AsRefStr, EnumProperty};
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

type EntMsg = EntertainmentMessage;

#[derive(Config)]
struct EntertainmentMessage {
    opinion: Vec<String>,
    spank: Vec<String>,
    new_drama: Vec<String>,
    office_drama: Vec<String>,
    piracy_drama: Vec<String>,
}

pub type EntMsgTy = EntertainmentMessageType;
#[non_exhaustive]
#[derive(AsRefStr)]
pub enum EntertainmentMessageType {
    #[strum(serialize = "entertainment.toml")]
    Opinion,
    Spank,
    PiracyDrama,
    OfficeDrama,
    NewDrama,
}

#[derive(Clone)]
pub struct Bot {
    pub http: Arc<Client>,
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

    pub fn send_message(&self) {
        todo!()
    }

    pub fn entertainment_message(&self, ty: EntMsgTy) -> String {
        let messages = &mut match ty {
            EntMsgTy::Opinion => EntMsg::from_file("entertainment.toml").unwrap().opinion,
            EntMsgTy::Spank => EntMsg::from_file("entertainment.toml").unwrap().spank,
            EntMsgTy::NewDrama => EntMsg::from_file("new_drama.toml").unwrap().new_drama,
            EntMsgTy::OfficeDrama => EntMsg::from_file("office_drama.toml").unwrap().office_drama,
            EntMsgTy::PiracyDrama => EntMsg::from_file("piracy_drama.toml").unwrap().piracy_drama,
        };

        fastrand::shuffle(messages);
        fastrand::choice(messages).unwrap().to_string()
    }
}
