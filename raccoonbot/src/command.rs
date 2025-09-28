use crate::command::entertainment::{choice, opinion};
use crate::{
    Bot,
    command::entertainment::{drama, piracy, play, spank},
};
use anyhow::{Context, Result, bail};
use std::sync::Arc;
use tracing::{debug, error, info};
use twilight_interactions::command::CreateCommand;
use twilight_model::{
    application::interaction::application_command::CommandData,
    channel::message::{Embed, MessageFlags},
    gateway::payload::incoming::InteractionCreate,
    http::interaction::{InteractionResponse, InteractionResponseType},
};
use twilight_util::builder::InteractionResponseDataBuilder;
// Twilight Interactions Docs: https://docs.rs/twilight-interactions/latest/twilight_interactions/

mod color;
mod entertainment;
mod restart;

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
        //color::ColorCommand::create_command().into(),
        // Entertainment interaction
        drama::Command::create_command().into(),
        piracy::Command::create_command().into(),
      //  play::Command::create_command().into(),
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
        //"play" => play::Command::handle(command, &interaction, &bot).await?,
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

/// Utility method to send a response
async fn send_response(
    interaction: InteractionCreate,
    bot: Arc<Bot>,
    content: &str,
    ephemeral: bool,
) {
    let client = bot.http.interaction(bot.app_id);

    let mut cmd_data = InteractionResponseDataBuilder::new().content(content);
    if ephemeral {
        cmd_data = cmd_data.flags(MessageFlags::EPHEMERAL);
    }

    let response = InteractionResponse {
        kind: InteractionResponseType::ChannelMessageWithSource,
        data: Some(cmd_data.build()),
    };

    if let Err(e) = client
        .create_response(interaction.id, &interaction.token, &response)
        .await
    {
        error!("There was an error sending the command response: {e}");
    }
}

async fn send_not_authorized_response(bot: Arc<Bot>, inter: InteractionCreate) {
    send_response(
        inter,
        bot,
        "You are not authorized to use this command!",
        true,
    )
    .await;
}

/// Utility method to send a response with an embed
async fn send_embed_response(
    interaction: InteractionCreate,
    ctx: Arc<Bot>,
    embeds: Vec<Embed>,
    ephemeral: bool,
) {
    let client = ctx.http.interaction(interaction.application_id);

    let mut data = InteractionResponseDataBuilder::new().embeds(embeds);

    if ephemeral {
        data = data.flags(MessageFlags::EPHEMERAL);
    }

    let response = InteractionResponse {
        kind: InteractionResponseType::ChannelMessageWithSource,
        data: Some(data.build()),
    };

    if let Err(e) = client
        .create_response(interaction.id, &interaction.token, &response)
        .await
    {
        error!("There was an error creating the command embed response: {e}")
    }
}
