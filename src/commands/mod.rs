use crate::commands::dev::restart::RestartCommand;
use crate::commands::entertainment::wordcloud::WordCloudCommand;
use crate::commands::rss::RssCommand;
use crate::core::event::EventData;
use crate::{
    Bot, commands::color::ColorCommand, commands::entertainment::drama::DramaCommand,
    commands::entertainment::piracy::PiracyCommand,
};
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
mod dev;
mod entertainment;
mod rss;

/// Registering the commands with Discord
pub async fn register_commands(bot: Arc<Bot>) -> Result<()> {
    let interaction_client = bot.http.interaction(bot.app_id);

    let commands = vec![
        ColorCommand::create_command().into(),
        // Entertainment commands
        DramaCommand::create_command().into(),
        PiracyCommand::create_command().into(),
        WordCloudCommand::create_command().into(),
        // RSS
        RssCommand::create_command().into(),
        // Dev commands
        RestartCommand::create_command().into(),
    ];

    // Register commands globally
    interaction_client.set_global_commands(&commands).await?;

    info!("Registered {} slash commands", commands.len());
    Ok(())
}

/// Command dispatcher
pub async fn dispatcher(
    bot: Arc<Bot>,
    cmd_data: CommandData,
    event_data: EventData,
    inter: InteractionCreate,
) -> Result<()> {
    match cmd_data.name.as_str() {
        "color" => ColorCommand::handle(cmd_data, inter, bot).await?,
        // Entertainment Commands
        "drama" => DramaCommand::handle(cmd_data, inter, bot).await,
        "piracy" => PiracyCommand::handle(cmd_data, inter, bot).await,
        "wordcloud" => WordCloudCommand::handle(cmd_data, inter, bot).await?,
        // Rss Commands
        "rss" => RssCommand::handle(cmd_data, event_data, inter, bot).await?,
        // Dev Commands
        "restart" => RestartCommand::handle(cmd_data, inter, bot).await,
        _ => debug!("{} command not registered", cmd_data.name),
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

    let mut cmd_data = InteractionResponseDataBuilder::new().embeds(embeds);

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
        error!("There was an error creating the command embed response: {e}")
    }
}
