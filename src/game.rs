use crate::Bot;
use crate::util::{InteractionExt, Response};
use anyhow::Result;
use derive_more::{Constructor, Display};
use std::ops::Deref;
use std::sync::Arc;
use strum::IntoEnumIterator;
use strum_macros::EnumIter;
use tracing::info;
use twilight_model::application::interaction::message_component::MessageComponentInteractionData;
use twilight_model::channel::message::Component;
use twilight_model::channel::message::component::{ActionRow, Button, ButtonStyle, ComponentType};
use twilight_model::gateway::payload::incoming::{InteractionCreate, MessageCreate};
use twilight_model::id::Id;
use twilight_model::id::marker::{ChannelMarker, GuildMarker, MessageMarker, UserMarker};
use twilight_util::builder::embed::{EmbedBuilder, EmbedFieldBuilder};

#[derive(Constructor)]
struct Discord {
    message: Id<MessageMarker>,
    channel: Id<ChannelMarker>,
    guild: Id<GuildMarker>,
    user: Id<UserMarker>,
    interaction: InteractionCreate,
}
struct Round {
    bot: Arc<Bot>,
    discord: Discord,
    player: Player,
    enemy: Enemy,
}

impl Round {
    pub fn new(bot: Arc<Bot>, interaction: InteractionCreate) -> Result<Self> {
        let discord = Discord {
            message: interaction.message_id()?,
            channel: interaction.channel_id()?,
            guild: interaction.guild_id()?,
            user: interaction.user_id()?,
            interaction,
        };

        let player = Player::new(discord.user);
        let enemy = Enemy::new();

        Ok(Self {
            bot: bot.clone(),
            discord,
            player,
            enemy,
        })
    }

    pub async fn fight(&mut self) -> Result<()> {
        self.start_msg().await;

        loop {
            if fastrand::choice([true, false]).unwrap() {
                self.enemy.attack();
                self.attack_msg().await;
            } else {
                self.player.attack();
                self.attack_msg().await;
            }

            if self.player.health <= 0 {
                self.end_msg().await;
                break Ok(());
            } else if self.enemy.health <= 0 {
                self.end_msg().await;
                break Ok(());
            }
        }
    }

    async fn start_msg(&self) {
        let desc = format!(
            "In the pit, we have <@{}> [{} HP] VS {} [{} HP]\nLet the fight begin!",
            self.discord.user.get(),
            self.player.health,
            self.enemy.ty,
            self.enemy.health
        );

        let embed = EmbedBuilder::new()
            .title("Valeenaland Fight")
            .description(desc)
            .build();

        self.discord
            .interaction
            .clone()
            .response()
            .embeds([embed])
            .components(None)
            .update(&self.bot)
            .await;
    }

    async fn attack_msg(&self) {
        let cur_embed_vec = &self.bot.cache.message(self.discord.message).unwrap().embed;
        let cur_embed = cur_embed_vec.clone().unwrap();

        let title = cur_embed[0].title.clone().unwrap_or("Title".to_string());
        let desc = cur_embed[0]
            .description
            .clone()
            .unwrap_or("Desc".to_string());
        let desc = format!("{desc}\nattack");
        let fields = cur_embed[0].fields.clone();

        let mut embed = EmbedBuilder::new().title(title).description(desc);

        for f in fields {
            embed = embed.field(f);
        }

        embed = embed.field(EmbedFieldBuilder::new("", "attack0").build());

        let _ = self
            .bot
            .http
            .update_message(self.discord.channel, self.discord.message)
            .embeds(Some(&[embed.build()]))
            .await;
    }

    async fn end_msg(&self) {
        let cur_embed_vec = &self.bot.cache.message(self.discord.message).unwrap().embed;
        let cur_embed = cur_embed_vec.clone().unwrap();

        let title = cur_embed[0].title.clone().unwrap_or("Title".to_string());
        let desc = cur_embed[0]
            .description
            .clone()
            .unwrap_or("Desc".to_string());
        let desc = format!("{desc}\nthe end");
        let fields = cur_embed[0].fields.clone();

        let mut embed = EmbedBuilder::new().title(title).description(desc);

        for f in fields {
            embed = embed.field(f);
        }

        let _ = self
            .bot
            .http
            .update_message(self.discord.channel, self.discord.message)
            .embeds(Some(&[embed.build()]))
            .await;
    }
}
#[derive(Display, Clone, Copy, EnumIter)]
enum EnemyTy {
    Werewolf,
    Dwarf,
    Troll,
}

pub trait Attack {
    fn attack(&mut self) -> Self;
}

impl Attack for Player {
    fn attack(&mut self) -> Self {
        self.health -= fastrand::i32(5..=10);
        *self
    }
}

impl Attack for Enemy {
    fn attack(&mut self) -> Self {
        self.health -= fastrand::i32(5..=10);
        *self
    }
}

#[derive(Copy, Clone)]
struct Player {
    user: Id<UserMarker>,
    // level: i32,
    //  money: i32,
    // strength: i32,
    health: i32,
}

impl Player {
    fn new(user: Id<UserMarker>) -> Self {
        Self {
            user,
            health: fastrand::i32(25..=30),
        }
    }
}

#[derive(Copy, Clone)]
struct Enemy {
    ty: EnemyTy,
    health: i32,
}

impl Enemy {
    fn new() -> Self {
        let enemy = fastrand::choice(EnemyTy::iter()).unwrap();

        Self {
            ty: enemy,
            health: fastrand::i32(25..=30),
        }
    }
}

pub async fn game_component_interacted(
    bot: Arc<Bot>,
    interaction: InteractionCreate,
    data: MessageComponentInteractionData,
) {
    match data.custom_id.as_str() {
        "GAME_STATS_BTN" => stats_btn_interacted(bot, interaction).await,
        "GAME_FIGHT_BTN" => {
            Round::new(bot, interaction).unwrap().fight().await.unwrap();
        }
        _ => {}
    }
}

async fn stats_btn_interacted(bot: Arc<Bot>, interaction: InteractionCreate) {
    let _ = interaction.response().defer(bot).await;
}

pub(crate) fn play_command_components() -> Component {
    let stats_btn = build_stats_btn();
    let fight_btn = build_fight_btn();
    Component::ActionRow(ActionRow {
        components: vec![fight_btn, stats_btn],
    })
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

#[test]
fn test_stats_comp() {
    let comp = build_stats_btn();
    assert_eq!(ComponentType::Button, comp.kind())
}

#[test]
fn test_fight_comp() {
    let comp = build_fight_btn();
    assert_eq!(ComponentType::Button, comp.kind())
}
