use anyhow::Result;
use twilight_http::Client;
use twilight_interactions::command::{CommandModel, CreateCommand, CommandOption};
use twilight_model::application::interaction::Interaction;
use twilight_model::channel::message::MessageFlags;
use twilight_model::http::interaction::{InteractionResponse, InteractionResponseType};
use twilight_util::builder::InteractionResponseDataBuilder;
use crate::context::Context;
use crate::config_manager::{GlobalConfig, UserConfig, DevConfig, ResponsePreferences, ResponseType};
use std::sync::Arc;

/// Configuration commands
#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "config", desc = "Bot configuration commands")]
pub enum ConfigCommand {
	#[command(name = "global")]
	Global(GlobalConfigCommand),
	#[command(name = "user")]
	User(UserConfigCommand),
	#[command(name = "dev")]
	Dev(DevConfigCommand),
	#[command(name = "show")]
	Show(ShowConfigCommand),
}

impl ConfigCommand {
	pub async fn run(&self, interaction: Interaction, client: &Client, ctx: Arc<Context>) -> Result<()> {
		match self {
			Self::Global(cmd) => cmd.run(interaction, client, ctx).await,
			Self::User(cmd) => cmd.run(interaction, client, ctx).await,
			Self::Dev(cmd) => cmd.run(interaction, client, ctx).await,
			Self::Show(cmd) => cmd.run(interaction, client, ctx).await,
		}
	}
}

/// Global configuration commands
#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "global", desc = "Manage global bot configuration")]
pub enum GlobalConfigCommand {
	#[command(name = "set-name")]
	SetName(SetBotNameCommand),
	#[command(name = "enable-command")]
	EnableCommand(EnableCommandCommand),
	#[command(name = "disable-command")]
	DisableCommand(DisableCommandCommand),
	#[command(name = "set-presence")]
	SetPresence(SetPresenceCommand),
}

impl GlobalConfigCommand {
	pub async fn run(&self, interaction: Interaction, client: &Client, ctx: Arc<Context>) -> Result<()> {
		// Check if user is admin
		let user_id = interaction.author_id().unwrap().get();
		if !ctx.config_manager().is_admin_user(user_id).await? {
			let client = client.interaction(interaction.application_id);
			let data = InteractionResponseDataBuilder::new()
				.content("❌ You don't have permission to modify global configuration.")
				.flags(MessageFlags::EPHEMERAL)
				.build();
			let response = InteractionResponse {
				kind: InteractionResponseType::ChannelMessageWithSource,
				data: Some(data)
			};
			client.create_response(interaction.id, &interaction.token, &response).await?;
			return Ok(());
		}

		match self {
			Self::SetName(cmd) => cmd.run(interaction, client, ctx).await,
			Self::EnableCommand(cmd) => cmd.run(interaction, client, ctx).await,
			Self::DisableCommand(cmd) => cmd.run(interaction, client, ctx).await,
			Self::SetPresence(cmd) => cmd.run(interaction, client, ctx).await,
		}
	}
}

/// User configuration commands
#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "user", desc = "Manage your user preferences")]
pub enum UserConfigCommand {
	#[command(name = "response-type")]
	ResponseType(SetResponseTypeCommand),
	#[command(name = "ephemeral")]
	Ephemeral(SetEphemeralCommand),
	#[command(name = "detailed-feedback")]
	DetailedFeedback(SetDetailedFeedbackCommand),
}

impl UserConfigCommand {
	pub async fn run(&self, interaction: Interaction, client: &Client, ctx: Arc<Context>) -> Result<()> {
		match self {
			Self::ResponseType(cmd) => cmd.run(interaction, client, ctx).await,
			Self::Ephemeral(cmd) => cmd.run(interaction, client, ctx).await,
			Self::DetailedFeedback(cmd) => cmd.run(interaction, client, ctx).await,
		}
	}
}

/// Dev configuration commands (admin only)
#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "dev", desc = "Development configuration (admin only)")]
pub enum DevConfigCommand {
	#[command(name = "debug-mode")]
	DebugMode(SetDebugModeCommand),
	#[command(name = "maintenance")]
	Maintenance(SetMaintenanceCommand),
	#[command(name = "add-admin")]
	AddAdmin(AddAdminCommand),
}

impl DevConfigCommand {
	pub async fn run(&self, interaction: Interaction, client: &Client, ctx: Arc<Context>) -> Result<()> {
		// Check if user is admin
		let user_id = interaction.author_id().unwrap().get();
		if !ctx.config_manager().is_admin_user(user_id).await? {
			let client = client.interaction(interaction.application_id);
			let data = InteractionResponseDataBuilder::new()
				.content("❌ You don't have permission to modify dev configuration.")
				.flags(MessageFlags::EPHEMERAL)
				.build();
			let response = InteractionResponse {
				kind: InteractionResponseType::ChannelMessageWithSource,
				data: Some(data)
			};
			client.create_response(interaction.id, &interaction.token, &response).await?;
			return Ok(());
		}

		match self {
			Self::DebugMode(cmd) => cmd.run(interaction, client, ctx).await,
			Self::Maintenance(cmd) => cmd.run(interaction, client, ctx).await,
			Self::AddAdmin(cmd) => cmd.run(interaction, client, ctx).await,
		}
	}
}

/// Individual command implementations
#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "set-name", desc = "Set bot display name")]
pub struct SetBotNameCommand {
	#[command(desc = "New bot display name")]
	pub name: String,
}

impl SetBotNameCommand {
	pub async fn run(&self, interaction: Interaction, client: &Client, ctx: Arc<Context>) -> Result<()> {
		let mut global_config = ctx.config_manager().get_global_config("main").await?
			.unwrap_or_default();

		global_config.bot_display_name = self.name.clone();
		ctx.config_manager().set_global_config("main", &global_config).await?;

		let client = client.interaction(interaction.application_id);
		let data = InteractionResponseDataBuilder::new()
			.content(format!("✅ Bot display name updated to: **{}**", self.name))
			.flags(MessageFlags::EPHEMERAL)
			.build();
		let response = InteractionResponse {
			kind: InteractionResponseType::ChannelMessageWithSource,
			data: Some(data)
		};
		client.create_response(interaction.id, &interaction.token, &response).await?;
		Ok(())
	}
}

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "response-type", desc = "Set your preferred response type")]
pub struct SetResponseTypeCommand {
	#[command(desc = "Response type: text, embed, reaction, or dm")]
	pub response_type: String,
}

impl SetResponseTypeCommand {
	pub async fn run(&self, interaction: Interaction, client: &Client, ctx: Arc<Context>) -> Result<()> {
		let user_id = interaction.author_id().unwrap().get();
		let mut user_config = ctx.config_manager().get_user_config_or_default(user_id).await?;

		let response_type = match self.response_type.to_lowercase().as_str() {
			"text" => ResponseType::Text,
			"embed" => ResponseType::Embed,
			"reaction" => ResponseType::ReactionOnly,
			"dm" => ResponseType::DirectMessage,
			_ => {
				let client = client.interaction(interaction.application_id);
				let data = InteractionResponseDataBuilder::new()
					.content("❌ Invalid response type. Use: text, embed, reaction, or dm")
					.flags(MessageFlags::EPHEMERAL)
					.build();
				let response = InteractionResponse {
					kind: InteractionResponseType::ChannelMessageWithSource,
					data: Some(data)
				};
				client.create_response(interaction.id, &interaction.token, &response).await?;
				return Ok(());
			}
		};

		user_config.response_preferences.response_type = response_type;
		ctx.config_manager().set_user_config(&user_config).await?;

		let client = client.interaction(interaction.application_id);
		let data = InteractionResponseDataBuilder::new()
			.content(format!("✅ Response type updated to: **{}**", self.response_type))
			.flags(MessageFlags::EPHEMERAL)
			.build();
		let response = InteractionResponse {
			kind: InteractionResponseType::ChannelMessageWithSource,
			data: Some(data)
		};
		client.create_response(interaction.id, &interaction.token, &response).await?;
		Ok(())
	}
}

/// Show configuration command
#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "show", desc = "Show current configuration")]
pub struct ShowConfigCommand {
	#[command(desc = "Config type: global, user, or dev")]
	pub config_type: Option<String>,
}

impl ShowConfigCommand {
	pub async fn run(&self, interaction: Interaction, client: &Client, ctx: Arc<Context>) -> Result<()> {
		let user_id = interaction.author_id().unwrap().get();
		let is_admin = ctx.config_manager().is_admin_user(user_id).await?;

		let config_info = match self.config_type.as_deref() {
			Some("global") if is_admin => {
				if let Some(config) = ctx.config_manager().get_global_config("main").await? {
					format!("**Global Configuration:**\n• Bot Name: {}\n• Enabled Commands: {}\n• Disabled Commands: {}\n• Rich Presence: {}",
						config.bot_display_name,
						config.enabled_commands.join(", "),
						if config.disabled_commands.is_empty() { "None".to_string() } else { config.disabled_commands.join(", ") },
						if config.rich_presence.enabled { &config.rich_presence.activity_name } else { "Disabled" }
					)
				} else {
					"❌ Global configuration not found.".to_string()
				}
			},
			Some("user") | None => {
				let config = ctx.config_manager().get_user_config_or_default(user_id).await?;
				format!("**Your Configuration:**\n• Response Type: {:?}\n• Ephemeral Responses: {}\n• Detailed Feedback: {}\n• Reaction Acknowledgment: {}",
					config.response_preferences.response_type,
					config.response_preferences.ephemeral_responses,
					config.response_preferences.detailed_feedback,
					config.response_preferences.reaction_acknowledgment
				)
			},
			Some("dev") if is_admin => {
				if let Some(config) = ctx.config_manager().get_dev_config("main").await? {
					format!("**Dev Configuration:**\n• Debug Mode: {}\n• Log Level: {}\n• Maintenance Mode: {}\n• Admin Users: {}",
						config.debug_mode,
						config.log_level,
						config.maintenance_mode,
						config.admin_users.len()
					)
				} else {
					"❌ Dev configuration not found.".to_string()
				}
			},
			_ => "❌ Invalid config type or insufficient permissions.".to_string(),
		};

		let client = client.interaction(interaction.application_id);
		let data = InteractionResponseDataBuilder::new()
			.content(config_info)
			.flags(MessageFlags::EPHEMERAL)
			.build();
		let response = InteractionResponse {
			kind: InteractionResponseType::ChannelMessageWithSource,
			data: Some(data)
		};
		client.create_response(interaction.id, &interaction.token, &response).await?;
		Ok(())
	}
}

// Placeholder implementations for other commands
#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "enable-command", desc = "Enable a command globally")]
pub struct EnableCommandCommand {
	#[command(desc = "Command to enable")]
	pub command: String,
}

impl EnableCommandCommand {
	pub async fn run(&self, _interaction: Interaction, _client: &Client, _ctx: Arc<Context>) -> Result<()> {
		// Implementation for enabling commands
		Ok(())
	}
}

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "disable-command", desc = "Disable a command globally")]
pub struct DisableCommandCommand {
	#[command(desc = "Command to disable")]
	pub command: String,
}

impl DisableCommandCommand {
	pub async fn run(&self, _interaction: Interaction, _client: &Client, _ctx: Arc<Context>) -> Result<()> {
		// Implementation for disabling commands
		Ok(())
	}
}

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "set-presence", desc = "Set bot rich presence")]
pub struct SetPresenceCommand {
	#[command(desc = "Activity text")]
	pub activity: String,
}

impl SetPresenceCommand {
	pub async fn run(&self, _interaction: Interaction, _client: &Client, _ctx: Arc<Context>) -> Result<()> {
		// Implementation for setting presence
		Ok(())
	}
}

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "ephemeral", desc = "Toggle ephemeral responses")]
pub struct SetEphemeralCommand {
	#[command(desc = "Enable ephemeral responses")]
	pub enabled: bool,
}

impl SetEphemeralCommand {
	pub async fn run(&self, _interaction: Interaction, _client: &Client, _ctx: Arc<Context>) -> Result<()> {
		// Implementation for ephemeral setting
		Ok(())
	}
}

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "detailed-feedback", desc = "Toggle detailed feedback")]
pub struct SetDetailedFeedbackCommand {
	#[command(desc = "Enable detailed feedback")]
	pub enabled: bool,
}

impl SetDetailedFeedbackCommand {
	pub async fn run(&self, _interaction: Interaction, _client: &Client, _ctx: Arc<Context>) -> Result<()> {
		// Implementation for detailed feedback setting
		Ok(())
	}
}

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "debug-mode", desc = "Toggle debug mode")]
pub struct SetDebugModeCommand {
	#[command(desc = "Enable debug mode")]
	pub enabled: bool,
}

impl SetDebugModeCommand {
	pub async fn run(&self, _interaction: Interaction, _client: &Client, _ctx: Arc<Context>) -> Result<()> {
		// Implementation for debug mode
		Ok(())
	}
}

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "maintenance", desc = "Toggle maintenance mode")]
pub struct SetMaintenanceCommand {
	#[command(desc = "Enable maintenance mode")]
	pub enabled: bool,
}

impl SetMaintenanceCommand {
	pub async fn run(&self, _interaction: Interaction, _client: &Client, _ctx: Arc<Context>) -> Result<()> {
		// Implementation for maintenance mode
		Ok(())
	}
}

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "add-admin", desc = "Add admin user")]
pub struct AddAdminCommand {
	#[command(desc = "User ID to add as admin")]
	pub user_id: String,
}

impl AddAdminCommand {
	pub async fn run(&self, _interaction: Interaction, _client: &Client, _ctx: Arc<Context>) -> Result<()> {
		// Implementation for adding admin
		Ok(())
	}
}

// Add Default implementations
impl Default for GlobalConfig {
	fn default() -> Self {
		Self {
			bot_display_name: "FMBY".to_string(),
			enabled_commands: vec!["config".to_string(), "dev".to_string(), "fun".to_string(), "util".to_string()],
			disabled_commands: vec![],
			rich_presence: Default::default(),
		}
	}
}