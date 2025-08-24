use crate::Context;
use crate::commands::{CommandHandler, CommandRunner, send_response};
use anyhow::{Context as AnyhowContext, Result};
use std::sync::Arc;
use twilight_interactions::command::{CommandModel, CreateCommand};
use twilight_model::application::interaction::application_command::CommandData;
use twilight_model::gateway::payload::incoming::InteractionCreate;
use crate::url::wiki_urls::WikiUrlFetcher;

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "dev", desc = "dev commands")]
pub enum DevCommand {
    #[command(name = "refreshdb")]
    RefreshDb(RefreshDbCommand),
	#[command(name = "restart")]
	Restart(RestartCommand)
}


impl CommandHandler for DevCommand {
    async fn handle(
        interaction: InteractionCreate,
        data: CommandData,
        ctx: Arc<Context>,
    ) -> Result<()> {
        let command =
            Self::from_interaction(data.into()).with_context(|| "failed to parse command data")?;

        match command {
            Self::RefreshDb(command) => command.run(interaction, ctx).await,
	        Self::Restart(command) => command.run(interaction, ctx).await,
        }
    }
}

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "restart", desc = "Restart the bot")]
pub struct RestartCommand;

impl CommandRunner for RestartCommand {
	async fn run(&self, interaction: InteractionCreate, ctx: Arc<Context>) -> Result<()> {
		let user_id = interaction.member
		                         .as_ref()
		                         .and_then(|member| member.user.as_ref())
		                         .map(|user| user.id.get())
		                         .unwrap_or(0);

		if user_id != AUTHORIZED_USER_ID {
			return Ok(());
		}


		send_response(
			interaction,
			ctx.clone(),
			"🔄 Starting wiki URLs refresh...",
			true,
		)
			.await?;

		Ok(())
	}
}


#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "refreshdb", desc = "Manually trigger the wiki urls fetching")]
#[allow(dead_code)]
pub struct RefreshDbCommand;

const AUTHORIZED_USER_ID: u64 = 231475499644223489;

impl CommandRunner for RefreshDbCommand {
	async fn run(&self, interaction: InteractionCreate, ctx: Arc<Context>) -> Result<()> {
		// Better authorization check
		let user_id = interaction.member
		                         .as_ref()
		                         .and_then(|member| member.user.as_ref())
		                         .map(|user| user.id.get())
		                         .unwrap_or(0);

		if user_id != AUTHORIZED_USER_ID {
			return Ok(());
		}

		send_response(
			interaction.clone(),
			ctx.clone(),
			"🔄 Starting wiki URLs refresh...",
			true,
		).await?;

		let channel_id = interaction.channel.clone().unwrap().id;
		tokio::spawn(async move {
			match WikiUrlFetcher::start_fetching(ctx.clone()).await {
				Ok(_) => {
					let _ = ctx.http.create_message(channel_id)
					           .content("The database has been refreshed!")
					           .await;
				}
				Err(e) => {
					let _ = ctx.http.create_message(channel_id)
					           .content(&format!("Database refresh failed: {}", e))
					           .await;
				}
			}
		});

		Ok(())
	}
}

