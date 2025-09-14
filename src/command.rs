use crate::core::event::EventData;

use crate::Bot;
use anyhow::Result;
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
mod guild;
mod restart;
mod rss;

/// Registering the interaction with Discord
pub async fn register_commands(bot: Arc<Bot>) -> Result<()> {
    let interaction_client = bot.http.interaction(bot.app_id);

    let commands = vec![
        color::ColorCommand::create_command().into(),
        // Entertainment interaction
        entertainment::DramaCommand::create_command().into(),
        entertainment::PiracyCommand::create_command().into(),
        entertainment::WordCloudCommand::create_command().into(),
        // RSS
        rss::RssCommand::create_command().into(),
        // Dev interaction
        restart::RestartCommand::create_command().into(),
        guild::GuildCommand::create_command().into(),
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
    event_data: EventData,
    interaction: InteractionCreate,
) -> Result<()> {
    match command.name.as_str() {
        "color" => color::ColorCommand::handle(command, interaction, bot).await?,
        // Entertainment Commands
        "drama" => entertainment::DramaCommand::handle(command, interaction, bot).await,
        "piracy" => entertainment::PiracyCommand::handle(command, interaction, bot).await,
        "wordcloud" => entertainment::WordCloudCommand::handle(command, interaction, bot).await?,
        // Rss Commands
        "rss" => rss::RssCommand::handle(command, interaction, bot).await?,
        // Dev Commands
        "restart" => restart::RestartCommand::handle(command, interaction, bot).await?,
        // Guild Command
        "guild" => guild::GuildCommand::handle(command, event_data, interaction, bot).await?,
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
