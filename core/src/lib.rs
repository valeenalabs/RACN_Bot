#![feature(box_into_inner)]

use crate::cache::CustomInMemoryCache;
use anyhow::Result;
use confique::Config;
use std::sync::Arc;
use strum::{AsRefStr, Display};
#[allow(unused_imports)]
use tracing::{error, info};
use twilight_http::Client;
use twilight_model::id::marker::ApplicationMarker;
use twilight_model::id::Id;

pub mod bookmark;
pub mod cache;
pub mod command;
pub mod drama;
pub mod event;
pub mod game;
pub mod util;
pub mod openrouter;

type EntMsg = EntertainmentMessage;

#[derive(Config)]
struct EntertainmentMessage {
    opinion: Vec<String>,
    spank: Vec<String>,
}

pub type EntMsgTy = EntertainmentMessageType;
#[non_exhaustive]
#[derive(AsRefStr)]
pub enum EntertainmentMessageType {
    #[strum(serialize = "entertainment.toml")]
    Opinion,
    Spank,
}

#[derive(Clone)]
pub struct Bot {
    pub http: Arc<Client>,
    pub app_id: Id<ApplicationMarker>,
    pub cache: Arc<CustomInMemoryCache>,
	pub identity: BotIdentity
}

#[derive(Clone, Display)]
#[derive(PartialEq)]
pub enum BotIdentity {
	Raccooneggs,
	Gooseegs,
}

impl Bot {
    pub async fn new(http: Client, identity: BotIdentity) -> Result<Arc<Self>> {
        let http = Arc::new(http);
        let app_id = http.current_user_application().await?.model().await?.id;
        let cache = Arc::new(CustomInMemoryCache::new());

        let bot = Arc::new(Self {
            http,
            app_id,
            cache,
	        identity
        });

        Ok(bot)
    }

    pub fn send_message(&self) {
        todo!()
    }

    pub fn entertainment_message(&self, ty: EntMsgTy) -> String {
        let messages = &mut match ty {
            EntMsgTy::Opinion => {
	            let conf = EntMsg::from_file
		            ("../../config/entertainment.toml").unwrap();
                conf.opinion
            }
            EntMsgTy::Spank => EntMsg::from_file("entertainment.toml").unwrap().spank,
        };

        fastrand::shuffle(messages);
        fastrand::choice(messages).unwrap().to_string()
    }
}
