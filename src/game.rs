use crate::Bot;
use crate::util::{InteractionExt, Response};
use anyhow::Result;
use std::sync::Arc;
use tracing::info;
use twilight_model::channel::message::component::{ActionRow, Button, ButtonStyle};
use twilight_model::channel::message::{Component, Embed};
use twilight_model::gateway::payload::incoming::InteractionCreate;
use twilight_model::id::Id;
use twilight_model::id::marker::UserMarker;
use twilight_util::builder::embed::EmbedBuilder;

pub struct Game;

struct Enemy {
    health: i32,
    defense: i32,
    strength: i32,
}

struct Player {
    user: Id<UserMarker>,
    health: i32,
    strength: i32,
    defense: i32,
}

trait Combat {
    fn attack(&self) -> i32;
}

impl Combat for Player {
    fn attack(&self) -> i32 {
        todo!()
    }
}

pub fn play(bot: &Arc<Bot>) -> (Embed, Component) {
    let components = {
        info!("building components...");
        build_components()
    };

    let embed = {
        info!("creating embed...");
        EmbedBuilder::new()
            .description("Welcome to the Raccoon Game!")
            .build()
    };

    info!("sending the stuff...");
    (embed, components)
}

pub async fn play_btn(interaction: InteractionCreate, bot: &Arc<Bot>) -> Result<()> {
    let response = interaction
        .clone()
        .response()
        .content(format!("<@{}> noob", interaction.user_id()?))
        .send(bot)
        .await;

    Ok(response)
}

fn build_components() -> Component {
    Component::ActionRow(ActionRow {
        components: Vec::from([Component::Button(Button {
            custom_id: Some("play".to_owned()),
            disabled: false,
            emoji: None,
            label: Some("Play!".to_owned()),
            style: ButtonStyle::Primary,
            url: None,
            sku_id: None,
        })]),
    })
}
