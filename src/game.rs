use crate::Bot;
use crate::util::{InteractionExt, Response};
use anyhow::Result;
use derive_more::Into;
use derive_new::new;
use std::sync::Arc;
use twilight_model::application::interaction::message_component::MessageComponentInteractionData;
use twilight_model::channel::message::Component;
use twilight_model::channel::message::component::{ActionRow, Button, ButtonStyle};
use twilight_model::gateway::payload::incoming::InteractionCreate;
use twilight_model::id::Id;
use twilight_model::id::marker::UserMarker;

struct Player {
    user: Id<UserMarker>,
    level: i32,
    money: i32,
    strength: i32,
    health: i32,
}

fn fetch_player(bot: Arc<Bot>, user: Id<UserMarker>) -> Player {
    todo!()
}

fn create_player(bot: Arc<Bot>, user: Id<UserMarker>) -> Player {
    todo!()
}

pub async fn game_component_interacted(
    bot: Arc<Bot>,
    interaction: InteractionCreate,
    data: MessageComponentInteractionData,
) {
    interaction.response().content("noob").send(&bot).await;
}

pub fn play_command_components() -> Vec<Component> {
    let stats_btn = build_stats_btn();
    let fight_btn = build_fight_btn();
    vec![fight_btn, stats_btn]
}

fn build_stats_btn() -> Component {
    Component::Button(Button {
        custom_id: Some("GAME_STATS_BTN".to_owned()),
        disabled: false,
        emoji: None,
        label: Some("Stats".to_owned()),
        style: ButtonStyle::Secondary,
        url: None,
        sku_id: None,
    })
}

fn build_fight_btn() -> Component {
    Component::Button(Button {
        custom_id: Some("GAME_FIGHT_BTN".to_owned()),
        disabled: false,
        emoji: None,
        label: Some("Fight".to_owned()),
        style: ButtonStyle::Primary,
        url: None,
        sku_id: None,
    })
}
