use crate::Bot;
use crate::util::interaction::Response;
use anyhow::Result;
use std::sync::Arc;
use std::time::Duration;
use strum::{Display, EnumIter, IntoEnumIterator};
use twilight_model::{
    channel::message::Embed,
    gateway::payload::incoming::InteractionCreate,
    id::Id,
    id::marker::UserMarker,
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
    pub fn new(
        bot: &Arc<Bot>,
        interaction: &InteractionCreate,
        user: Id<UserMarker>,
    ) -> Result<Self> {
        let enemy = Enemy::new();
        let player = Player::new(user);
        let interaction = interaction.to_owned();
        let next_turn = fastrand::choice(Character::iter()).unwrap();
        let bot = bot.to_owned();

        Ok(Self {
            bot,
            interaction,
            player,
            enemy,
            next_turn,
            embed: EmbedBuilder::new().build(),
        })
    }

    /// Manages the game
    pub async fn play(&mut self) {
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

    /// Called at the start of the game to update the interaction message with the embed
    async fn send_start_embed(&mut self) {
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

    /// Checks if either the player or the enemy has their health at or below 0
    /// If so, returns who
    fn is_character_dead(&self) -> Option<Character> {
        if self.enemy.health <= 0 {
            Some(Character::Enemy)
        } else if self.player.health <= 0 {
            Some(Character::Player)
        } else {
            None
        }
    }

    /// When someone wins
    async fn game_over(&self, dead: Character) {
        let desc = self.embed.description.as_deref().unwrap();

        // Checks who is dead and sets the opponent as winner
        let winner_name = match dead {
            Character::Enemy => self.player.name.to_owned(),
            Character::Player => self.enemy.name.to_owned(),
        };

        let message = format!("{desc}\nGame over! Winner: {winner_name}");
        let embed = EmbedBuilder::new()
            .description(message)
            .field(self.embed.fields[0].clone())
            .field(self.embed.fields[1].clone())
            .build();
        let _ = self
            .interaction
            .clone()
            .response()
            .embeds([embed])
            .update(&self.bot)
            .await;
    }

    /// Manages the turn of the player
    async fn player_turn(&mut self) {
        let damage = self.enemy.attack();
        self.enemy.health -= damage;
        self.next_turn = Character::Enemy;
        self.attack_message(Character::Player, damage).await;
    }

    /// Manages the turn of the enemy
    async fn enemy_turn(&mut self) {
        let damage = self.enemy.attack();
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
    name: String,
    health: Health,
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
            name,
            health: fastrand::i32(20..=30),
        }
    }
}

#[derive(Debug)]
pub struct Enemy {
    name: String,
    health: Health,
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
        }
    }
}
