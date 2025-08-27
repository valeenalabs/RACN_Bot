use crate::commands::role_commands::ColorCommand;
use crate::{
    Context, commands::dev::DevCommand,
    commands::rss_commands::RssCommand, commands::util::UtilCommand,
};
use anyhow::Result;
use std::sync::Arc;
use tracing::{debug, info};
use twilight_interactions::command::CreateCommand;
use twilight_model::application::interaction::application_command::CommandData;
use twilight_model::channel::message::{Embed, MessageFlags};
use twilight_model::gateway::payload::incoming::InteractionCreate;
use twilight_model::http::interaction::{InteractionResponse, InteractionResponseType};
use twilight_util::builder::InteractionResponseDataBuilder;
use crate::commands::entertainment::drama::{DramaCommand, PiracyDramaCommand, RoastCommand};
// Twilight Interactions Docs: https://docs.rs/twilight-interactions/latest/twilight_interactions/

pub mod dev;
pub mod entertainment;
pub mod role_commands;
pub mod rss_commands;
pub mod util;

pub trait CommandRunner {
    async fn run(&self, interaction: InteractionCreate, ctx: Arc<Context>) -> Result<()>;
}

pub trait CommandHandler {
    async fn handle(
        interaction: InteractionCreate,
        data: CommandData,
        ctx: Arc<Context>,
    ) -> Result<()>;
}

pub async fn register_commands(ctx: Arc<Context>) -> Result<()> {
	let interaction_client = ctx.http.interaction(ctx.app_id);

	// Get all commands that need to be registered
	let commands = vec![
		DevCommand::create_command().into(),
		UtilCommand::create_command().into(),
		RssCommand::create_command().into(),
		ColorCommand::create_command().into(),
		RoastCommand::create_command().into(),
		PiracyDramaCommand::create_command().into(),
		DramaCommand::create_command().into(),
	];

	// Register commands globally
	interaction_client.set_global_commands(&commands).await?;

	info!("Registered {} slash commands", commands.len());
	Ok(())
}

pub async fn dispatcher(
    ctx: Arc<Context>,
    interaction: InteractionCreate,
    cmd_data: Box<CommandData>,
) -> Result<()> {
    // Route to appropriate command handler based on command name
    match cmd_data.name.as_str() {
        "dev" => DevCommand::handle(interaction, *cmd_data, Arc::clone(&ctx)).await?,
        "util" => UtilCommand::handle(interaction, *cmd_data, Arc::clone(&ctx)).await?,
        "rss" => RssCommand::handle(interaction, *cmd_data, Arc::clone(&ctx)).await?,
        "color" => ColorCommand::handle(interaction, *cmd_data, Arc::clone(&ctx)).await?,
	    "roast" => RoastCommand::handle(interaction, Arc::clone(&ctx)).await?,
	    "piracy" => PiracyDramaCommand::handle(interaction, Arc::clone(&ctx)).await?,
	    "drama" => DramaCommand::handle(interaction, Arc::clone(&ctx)).await?,
        _ => debug!("Unhandled command: {}", cmd_data.name),
    }

    Ok(())
}


async fn send_response(
	interaction: InteractionCreate,
	ctx: Arc<Context>,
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

async fn send_embed_response(
    interaction: InteractionCreate,
    ctx: Arc<Context>,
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
