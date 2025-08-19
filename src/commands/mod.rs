use anyhow::Result;
use twilight_http::Client;
use twilight_model::application::interaction::Interaction;
use twilight_model::application::interaction::application_command::CommandData;
use twilight_model::channel::message::MessageFlags;
use twilight_model::gateway::payload::incoming::InteractionCreate;
use twilight_model::http::interaction::{InteractionResponse, InteractionResponseType};
use twilight_util::builder::InteractionResponseDataBuilder;
/*
impl XkcdCommand {
    /// Handle incoming `/xkcd` commands.
    pub async fn handle(
        interaction: Interaction,
        data: CommandData,
        client: &Client,
    ) -> anyhow::Result<()> {
        // Parse the command data into a structure using twilight-interactions.
        let command =
            XkcdCommand::from_interaction(data.into()).context("failed to parse command data")?;

        // Call the appropriate subcommand.
        match command {
            XkcdCommand::Latest(command) => command.run(interaction, client).await,
            XkcdCommand::Number(command) => command.run(interaction, client).await,
            XkcdCommand::Random(command) => command.run(interaction, client).await,
        }
    }
}
 */

/*
impl XkcdCommand {
    /// Handle incoming `/xkcd` commands.
    pub async fn handle(
        interaction: Interaction,
        data: CommandData,
        client: &Client,
    ) -> anyhow::Result<()> {
        // Parse the command data into a structure using twilight-interactions.
        let command =
            XkcdCommand::from_interaction(data.into()).context("failed to parse command data")?;

        // Call the appropriate subcommand.
        match command {
            XkcdCommand::Latest(command) => command.run(interaction, client).await,
            XkcdCommand::Number(command) => command.run(interaction, client).await,
            XkcdCommand::Random(command) => command.run(interaction, client).await,
        }
    }
}
 */

pub trait CommandRunner {
    async fn run(
        &self,
        interaction: InteractionCreate,
        ctx: std::sync::Arc<crate::Context>,
    ) -> Result<()>;
}

pub trait CommandHandler {
    async fn handle(
        interaction: InteractionCreate,
        data: CommandData,
        ctx: std::sync::Arc<crate::Context>,
    ) -> Result<()>;
}

async fn send_response(
    interaction: &Interaction,
    client: &Client,
    content: &str,
    ephemeral: bool,
) -> Result<()> {
    let client = client.interaction(interaction.application_id);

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

pub mod dev;
pub mod util;
// TODO: Re-enable these after updating their CommandHandler/CommandRunner implementations
// pub mod entertainment;
// pub mod rss;
// pub mod wiki;
// pub mod global_config;
// pub mod user_settings;
