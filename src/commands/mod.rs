use crate::commands::entertainment::wordcloud::WordCloudCommand;
use crate::commands::rss::RssCommand;
use crate::{
    Bot, commands::color::ColorCommand, commands::entertainment::drama::DramaCommand,
    commands::entertainment::piracy::PiracyCommand, commands::entertainment::roast::RoastCommand,
};
use anyhow::Result;
use std::sync::Arc;
use tracing::{debug, info};
use twilight_interactions::command::CreateCommand;
use twilight_model::{
    application::interaction::application_command::CommandData,
    channel::message::{Embed, MessageFlags},
    gateway::payload::incoming::InteractionCreate,
    http::interaction::{InteractionResponse, InteractionResponseType},
};
use twilight_util::builder::InteractionResponseDataBuilder;
use crate::commands::dev::restart::RestartCommand;
// Twilight Interactions Docs: https://docs.rs/twilight-interactions/latest/twilight_interactions/

mod color;
mod dev;
mod entertainment;
mod rss;

/// Registering the commands with Discord
pub async fn register_commands(ctx: Arc<Bot>) -> Result<()> {
    let interaction_client = ctx.http.interaction(ctx.app_id);

    let commands = vec![
        ColorCommand::create_command().into(),
        // Entertainment commands
        DramaCommand::create_command().into(),
        RoastCommand::create_command().into(),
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
pub async fn dispatcher(bot: Arc<Bot>, data: CommandData, inter: InteractionCreate) -> Result<()> {
    match data.name.as_str() {
        "color" => ColorCommand::handle(data, inter, bot).await?,
        // Entertainment Commands
        "drama" => DramaCommand::handle(data, inter, bot).await?,
        "piracy" => PiracyCommand::handle(data, inter, bot).await?,
        "wordcloud" => WordCloudCommand::handle(data, inter, bot).await?,
        // Rss Commands
        "rss" => RssCommand::handle(data, inter, bot).await?,
	    // Dev Commands
	    "restart" => RestartCommand::handle(data, inter, bot).await,
        _ => debug!("{} command not registered", data.name),
    }

    Ok(())
}

/// Utility method to send a response
async fn send_response(
    interaction: InteractionCreate,
    ctx: Arc<Bot>,
    content: &str,
    ephemeral: bool,
) -> Result<()> {
    let client = ctx.http.interaction(interaction.application_id);

    let mut data = InteractionResponseDataBuilder::new().content(content);
    if ephemeral {
        data = data.flags(MessageFlags::EPHEMERAL);
    }

    let response = InteractionResponse {
        kind: InteractionResponseType::ChannelMessageWithSource,
        data: Some(data.build()),
    };

    client
        .create_response(interaction.id, &interaction.token, &response)
        .await?;

    Ok(())
}

async fn send_not_authorized_response(bot: Arc<Bot>, inter: InteractionCreate) {
    let _ = send_response(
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
) -> Result<()> {
    let client = ctx.http.interaction(interaction.application_id);

    let mut data = InteractionResponseDataBuilder::new().embeds(embeds);

    if ephemeral {
        data = data.flags(MessageFlags::EPHEMERAL);
    }

    let response = InteractionResponse {
        kind: InteractionResponseType::ChannelMessageWithSource,
        data: Some(data.build()),
    };

    client
        .create_response(interaction.id, &interaction.token, &response)
        .await?;

    Ok(())
}
