use anyhow::Result;
use twilight_http::Client;
use twilight_interactions::command::{CommandModel, CreateCommand};
use twilight_model::application::interaction::Interaction;
use std::sync::Arc;

// Module declarations
pub mod config;
pub mod dev;
pub mod fun;
pub mod util;

// Re-export individual command structs only
pub use config::{ShowConfigCommand, SetBotNameCommand, RssEnableCommand, RssDisableCommand};
pub use dev::{RestartCommand, RefreshDbCommand};
pub use util::{PingCommand, InfoCommand};

/// Trait for command handling - provides consistent interface
pub trait CommandHandler {
    async fn run(&self, interaction: Interaction, client: &Client) -> Result<()>;
}

/// Configuration commands - top level command
#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "config", desc = "Bot configuration commands")]
pub enum ConfigCommand {
    #[command(name = "show")]
    Show(config::ShowConfigCommand),
    #[command(name = "set-name")]
    SetName(config::SetBotNameCommand),
    #[command(name = "rss")]
    Rss(ConfigRssGroup),
}

/// RSS configuration subcommand group
#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "rss", desc = "RSS configuration commands")]
pub enum ConfigRssGroup {
    #[command(name = "enable")]
    Enable(config::RssEnableCommand),
    #[command(name = "disable")]
    Disable(config::RssDisableCommand),
}

/// Development commands - top level command
#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "dev", desc = "Development and maintenance commands")]
pub enum DevCommand {
    #[command(name = "restart")]
    Restart(dev::RestartCommand),
    #[command(name = "refresh-db")]
    RefreshDb(dev::RefreshDbCommand),
}

/// Utility commands - top level command
#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "util", desc = "Utility commands")]
pub enum UtilCommand {
    #[command(name = "ping")]
    Ping(util::PingCommand),
    #[command(name = "info")]
    Info(util::InfoCommand),
}

/// Fun commands - import from fun.rs
pub use fun::FunCommand;

impl ConfigCommand {
    pub async fn run(&self, interaction: Interaction, client: &Client, ctx: Arc<crate::context::Context>) -> Result<()> {
        match self {
            Self::Show(cmd) => cmd.run(interaction, client, ctx).await,
            Self::SetName(cmd) => cmd.run(interaction, client, ctx).await,
            Self::Rss(group) => group.run(interaction, client, ctx).await,
        }
    }
}

impl ConfigRssGroup {
    pub async fn run(&self, interaction: Interaction, client: &Client, ctx: Arc<crate::context::Context>) -> Result<()> {
        match self {
            Self::Enable(cmd) => cmd.run(interaction, client, ctx).await,
            Self::Disable(cmd) => cmd.run(interaction, client, ctx).await,
        }
    }
}

impl DevCommand {
    pub async fn run(&self, interaction: Interaction, client: &Client) -> Result<()> {
        match self {
            Self::Restart(cmd) => cmd.run(interaction, client).await,
            Self::RefreshDb(cmd) => cmd.run(interaction, client).await,
        }
    }
}

impl UtilCommand {
    pub async fn run(&self, interaction: Interaction, client: &Client) -> Result<()> {
        match self {
            Self::Ping(cmd) => cmd.run(interaction, client).await,
            Self::Info(cmd) => cmd.run(interaction, client).await,
        }
    }
}
