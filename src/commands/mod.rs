use crate::commands::role_commands::ColorCommand;
use crate::{
    Context, commands::dev::DevCommand, commands::entertainment::EntertainmentCommand,
    commands::rss_commands::RssCommand, commands::util::UtilCommand,
};
use anyhow::Result;
use std::sync::Arc;
use tracing::debug;
use twilight_model::application::interaction::application_command::CommandData;
use twilight_model::channel::message::{Embed, MessageFlags};
use twilight_model::gateway::payload::incoming::InteractionCreate;
use twilight_model::http::interaction::{InteractionResponse, InteractionResponseType};
use twilight_util::builder::InteractionResponseDataBuilder;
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

pub async fn dispatcher(
    ctx: Arc<Context>,
    interaction: InteractionCreate,
    cmd_data: Box<CommandData>,
) -> Result<()> {
    // Route to appropriate command handler based on command name
    match cmd_data.name.as_str() {
        "dev" => DevCommand::handle(interaction, *cmd_data, Arc::clone(&ctx)).await?,
        "util" => UtilCommand::handle(interaction, *cmd_data, Arc::clone(&ctx)).await?,
        "fun" => EntertainmentCommand::handle(interaction, *cmd_data, Arc::clone(&ctx)).await?,
        "rss" => RssCommand::handle(interaction, *cmd_data, Arc::clone(&ctx)).await?,
        "color" => ColorCommand::handle(interaction, *cmd_data, Arc::clone(&ctx)).await?,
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
