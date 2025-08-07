use anyhow::{Context as AnyhowContext, Result};
use std::sync::Arc;
use twilight_interactions::command::{CommandModel, CreateCommand};
use twilight_model::channel::message::MessageFlags;
use twilight_model::application::interaction::{application_command::CommandData, Interaction};
use twilight_model::http::interaction::{InteractionResponse, InteractionResponseType};
use twilight_util::builder::InteractionResponseDataBuilder;

use crate::Context;

macro_rules! simple_command {
    ($name:ident, $cmd_name:literal, $desc:literal, $response:expr) => {
        #[derive(CommandModel, CreateCommand, Debug)]
        #[command(name = $cmd_name, desc = $desc)]
        pub struct $name;

        impl SlashCommand for $name {
            async fn run(&self, interaction: &Interaction, ctx: Arc<Context>) -> Result<()> {
                let response = $response;
                ctx.interaction()
                   .create_response(interaction.id, &interaction.token, &response)
                   .await?;
                Ok(())
            }
        }
    };
}

macro_rules! command_with_handler {
    ($name:ident, $cmd_name:literal, $desc:literal) => {
        #[derive(CommandModel, CreateCommand, Debug)]
        #[command(name = $cmd_name, desc = $desc)]
        pub struct $name;

        impl SlashCommand for $name {
            async fn run(&self, interaction: &Interaction, ctx: Arc<Context>) -> Result<()> {
                self.handle(interaction, ctx).await
            }
        }

        impl $name {
            async fn handle(&self, interaction: &Interaction, ctx: Arc<Context>) -> Result<()> {
                let response = ResponseHelper::ephemeral("Command not implemented yet");
                ctx.interaction()
                   .create_response(interaction.id, &interaction.token, &response)
                   .await?;
                Ok(())
            }
        }
    };
}

// Single trait that handles everything
pub trait SlashCommand {
	async fn run(&self, interaction: &Interaction, ctx: Arc<Context>) -> Result<()>;
}

// Helper for building responses
pub struct ResponseHelper;

impl ResponseHelper {
	pub fn ephemeral(content: impl Into<String>) -> InteractionResponse {
		InteractionResponse {
			kind: InteractionResponseType::ChannelMessageWithSource,
			data: Some(
				InteractionResponseDataBuilder::new()
					.content(content.into())
					.flags(MessageFlags::EPHEMERAL)
					.build()
			),
		}
	}

	pub fn public(content: impl Into<String>) -> InteractionResponse {
		InteractionResponse {
			kind: InteractionResponseType::ChannelMessageWithSource,
			data: Some(
				InteractionResponseDataBuilder::new()
					.content(content.into())
					.build()
			),
		}
	}

	pub fn error(message: impl Into<String>) -> InteractionResponse {
		Self::ephemeral(format!("❌ Error: {}", message.into()))
	}

	pub fn success(message: impl Into<String>) -> InteractionResponse {
		Self::ephemeral(format!("✅ {}", message.into()))
	}

	pub fn info(message: impl Into<String>) -> InteractionResponse {
		Self::ephemeral(format!("ℹ️ {}", message.into()))
	}
}

macro_rules! register_commands {
    ($enum_name:ident, $($variant:ident($struct_name:ident)),+) => {
        #[derive(CommandModel, CreateCommand, Debug)]
        #[command(name = "fmby", desc = "Fmby Commands")]
        pub enum $enum_name {
            $(
                #[command(name = stringify!($variant).to_lowercase())]
                $variant($struct_name),
            )+
        }

        impl $enum_name {
            pub async fn handle(interaction: &Interaction, data: CommandData, ctx: Arc<Context>) -> Result<()> {
                let command = $enum_name::from_interaction(data.into()).context("Failed to parse command data!")?;

                match command {
                    $(
                        $enum_name::$variant(command) => command.run(interaction, ctx).await,
                    )+
                }
            }
        }
    };
}

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "fmby", desc = "Fmby Commands")]
pub enum FMBYCommand {
	#[command(name = "hello")]
	Hello(FMBYHelloCommand),
}

impl FMBYCommand {
	pub async fn handle(interaction: &Interaction, data: CommandData, ctx: Arc<Context>) -> Result<()> {
		let command = FMBYCommand::from_interaction(data.into()).context("Failed to parse command data!")?;

		match command {
			FMBYCommand::Hello(command) => command.run(interaction, ctx).await,
		}
	}
}

// Example 1: Simple command with static response
// Use this for commands that always return the same response
// Parameters: (StructName, "command-name", "description", response)
simple_command!(FMBYHelloCommand, "hello", "Say hello to the bot", 
    ResponseHelper::ephemeral("Hello! This is an ephemeral message only you can see."));

// Example 2: Commands with custom handlers
// Use this for commands that need dynamic behavior, API calls, database queries, etc.
// Parameters: (StructName, "command-name", "description")
// After using this macro, implement the handle() method for your custom logic
command_with_handler!(FMBYDramaCommand, "drama", "Get the latest drama");
command_with_handler!(FMBYHelpCommand, "help", "Show help information");
command_with_handler!(FMBYSearchCommand, "search", "Search FMHY database");
command_with_handler!(FMBYSettingsCommand, "settings", "Manage bot settings");
