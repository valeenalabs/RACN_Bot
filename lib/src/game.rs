use crate::cache::message::MinimalCachedMessage;
use crate::util::InteractionExt;
use crate::{Bot, util::Response};
use anyhow::Result;
use std::sync::Arc;
use std::time::Duration;
use strum::{Display, EnumIter, IntoEnumIterator};
use tracing::info;
use twilight_model::{
    channel::message::component::{ActionRow, Button, ButtonStyle, ComponentType},
    channel::message::{Component, Embed},
    gateway::payload::incoming::{InteractionCreate, MessageCreate},
    id::Id,
    id::marker::{ChannelMarker, GuildMarker, MessageMarker, UserMarker},
};
use twilight_util::builder::embed::{EmbedBuilder, EmbedFieldBuilder};

type Health = i32;
type Damage = i32;

pub struct Game {
    bot: Arc<Bot>,
    interaction: InteractionCreate,
    player: Player,
    enemy: Enemy,
    next_turn: Character,
    embed: Embed,
}

impl Game {
    #[unsafe(no_mangle)]
    pub fn new(
        bot: &Arc<Bot>,
        interaction: &InteractionCreate,
        user: Id<UserMarker>,
    ) -> Result<Self> {
        info!("new");

        let enemy = Enemy::new();
        let player = Player::new(user);
        let interaction = interaction.to_owned();
        let next_turn = fastrand::choice(Character::iter()).unwrap();
        let bot = bot.to_owned();

        info!("new 2");
        Ok(Self {
            bot,
            interaction,
            player,
            enemy,
            next_turn,
            embed: EmbedBuilder::new().build(),
        })
    }

    #[unsafe(no_mangle)]
    pub async fn play(&mut self) {
        info!("play");
        self.send_start_embed().await;
        loop {
            // Wait 2 seconds
            tokio::time::sleep(Duration::from_secs(1)).await;

            if let Some(dead) = self.is_character_dead() {
                self.game_over(dead).await;
                break;
            }

            tokio::time::sleep(Duration::from_secs(1)).await;

            match self.next_turn {
                Character::Player => self.player_turn().await,
                Character::Enemy => self.enemy_turn().await,
            }
        }
    }

    #[unsafe(no_mangle)]
    async fn send_start_embed(&mut self) {
        info!("start embed");
        let description = format!(
            "The game is starting! {} [{} HP] VS {} [{} HP]",
            self.player.name, self.player.health, self.enemy.name, self.enemy.health
        );
        let title = String::from("The Raccooneggs Arena");

        let embed = EmbedBuilder::new()
            .description(description)
            .title(title)
            .build();

        self.embed = embed.clone();
        let _ = self
            .interaction
            .clone()
            .response()
            .embeds([embed])
            .update(&self.bot)
            .await;
    }

    #[unsafe(no_mangle)]
    fn is_character_dead(&self) -> Option<Character> {
        if self.enemy.health <= 0 {
            info!("Enemy Dead");
            Some(Character::Enemy)
        } else if self.player.health <= 0 {
            info!("Player Dead");
            Some(Character::Player)
        } else {
            None
        }
    }

    #[unsafe(no_mangle)]
    async fn game_over(&self, winner: Character) {
        let desc = self.embed.description.as_deref().unwrap();

        let winner_name = match winner {
            Character::Player => self.player.name.to_owned(),
            Character::Enemy => self.enemy.name.to_owned(),
        };

        let message = format!("{desc}\nGame over! Winner: {winner_name}");
        let embed = EmbedBuilder::new().description(message).build();
        let _ = self
            .interaction
            .clone()
            .response()
            .embeds([embed])
            .update(&self.bot)
            .await;
    }

    async fn player_turn(&mut self) {
        let damage = self.enemy.attack();
        self.enemy.health -= damage;
        self.next_turn = Character::Enemy;
        self.attack_message(Character::Player, damage).await;
    }

    async fn enemy_turn(&mut self) {
        let damage = self.enemy.attack();
        info!("Enemy turn: {damage} dmg");
        self.player.health -= damage;
        self.next_turn = Character::Player;
        self.attack_message(Character::Enemy, damage).await;
    }

    async fn attack_message(&mut self, attacker: Character, damage: Damage) {
        let desc = &mut self.embed.description.as_deref().unwrap();
        let name = match attacker {
            Character::Enemy => &mut self.enemy.name,
            Character::Player => &mut self.player.name,
        };

        let message = format!("{desc}\n {name} deals {damage} HP to their opponent!");
        let player_field = EmbedFieldBuilder::new(
            "Player",
            format!(
                "{} \
		HP",
                self.player.health
            ),
        )
        .build();
        let enemy_field = EmbedFieldBuilder::new(
            self.enemy.name.to_string(),
            format!(
                "{} \
		HP",
                self.enemy.health
            ),
        )
        .build();
        let embed = EmbedBuilder::new()
            .description(message)
            .field(player_field)
            .field(enemy_field)
            .build();
        self.embed = embed.clone();
        let _ = self
            .interaction
            .clone()
            .response()
            .embeds([embed])
            .update(&self.bot)
            .await;
    }
}

#[derive(EnumIter, Display)]
enum Character {
    Player,
    Enemy,
}
trait Combat {
    fn attack(&self) -> Damage;
}

pub struct Player {
    user: Id<UserMarker>,
    name: String,
    health: Health,
    damage_history: Vec<Damage>,
}

impl Combat for Player {
    fn attack(&self) -> Damage {
        fastrand::i32(3..=7)
    }
}

impl Player {
    fn new(user: Id<UserMarker>) -> Self {
        let name = format!("<@{}>", user.get());
        Self {
            user,
            name,
            health: fastrand::i32(20..=30),
            damage_history: Vec::new(),
        }
    }
}

#[derive(Debug)]
pub struct Enemy {
    name: String,
    health: Health,
    damage_history: Vec<Damage>,
}

impl Combat for Enemy {
    fn attack(&self) -> Damage {
        fastrand::i32(3..=7)
    }
}

impl Enemy {
    fn new() -> Self {
        Self {
            name: fastrand::choice(["Werewolf", "Dwarf", "Troll"])
                .unwrap()
                .to_string(),
            health: fastrand::i32(20..=30),
            damage_history: Vec::new(),
        }
    }
}
