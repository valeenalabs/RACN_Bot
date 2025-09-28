use crate::command::entertainment::{choice, opinion};
use crate::{
    Bot,
    command::entertainment::{drama, piracy, play, spank},
};
use anyhow::{Result};
use std::sync::Arc;
use tracing::{debug, info};
use twilight_interactions::command::CreateCommand;
use twilight_model::{
    application::interaction::application_command::CommandData,
    gateway::payload::incoming::InteractionCreate,
};
// Twilight Interactions Docs: https://docs.rs/twilight-interactions/latest/twilight_interactions/

mod color;
mod entertainment;
mod restart;

#[allow(async_fn_in_trait)]
pub trait Handle {
    async fn handle(
        command: CommandData,
        interaction: &InteractionCreate,
        bot: &Arc<Bot>,
    ) -> Result<()>;
}
/// Registering the interaction with Discord
pub async fn register_commands(bot: Arc<Bot>) -> Result<()> {
    let interaction_client = bot.http.interaction(bot.app_id);
    let commands = vec![
        color::ColorCommand::create_command().into(),
        // Entertainment interaction
        drama::Command::create_command().into(),
        piracy::Command::create_command().into(),
        play::Command::create_command().into(),
        choice::Command::create_command().into(),
        opinion::Command::create_command().into(),
        // RSS
        // Dev interaction
        restart::RestartCommand::create_command().into(),
        spank::Command::create_command().into(),
    ];
    // Register interaction globally
    interaction_client.set_global_commands(&commands).await?;
    info!("Registered {} slash interaction", commands.len());
    Ok(())
}

/// Command dispatcher
pub async fn dispatcher(
    bot: Arc<Bot>,
    command: CommandData,
    interaction: InteractionCreate,
) -> Result<()> {
    match command.name.as_str() {
        "color" => color::ColorCommand::handle(command, &interaction, &bot).await?,
        // Entertainment Commands
        "drama" => drama::Command::handle(command, &interaction, &bot).await?,
        "piracy" => piracy::Command::handle(command, &interaction, &bot).await?,
        "play" => play::Command::handle(command, &interaction, &bot).await?,
        "choice" => choice::Command::handle(command, &interaction, &bot).await?,
        "opinion" => opinion::Command::handle(command, &interaction, &bot).await?,
        // Dev Commands
        "restart" => restart::RestartCommand::handle(command, &interaction, &bot).await?,
        "spank" => spank::Command::handle(command, &interaction, &bot).await?,
        // Guild Command
        _ => debug!("{} command not registered", command.name),
    }
    Ok(())
}
