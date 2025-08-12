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

// Re-export command types
pub use config::ConfigCommand;
pub use dev::DevCommand;
pub use fun::FunCommand;
pub use util::UtilCommand;

/// Trait for command handling - provides consistent interface
pub trait CommandHandler {
    async fn run(&self, interaction: Interaction, client: &Client) -> Result<()>;
}

/// Main command router that handles all slash command prefixes
#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "fmby", desc = "FMBY bot commands")]
pub enum FmbyCommand {
    #[command(name = "config")]
    Config(ConfigCommand),
    #[command(name = "dev")]
    Dev(DevCommand),
    #[command(name = "fun")]
    Fun(FunCommand),
    #[command(name = "util")]
    Util(UtilCommand),
}

impl FmbyCommand {
    pub async fn run(&self, interaction: Interaction, client: &Client, ctx: Arc<crate::context::Context>) -> Result<()> {
        match self {
            Self::Config(cmd) => cmd.run(interaction, client, ctx).await,
            Self::Dev(cmd) => cmd.run(interaction, client).await,
            Self::Fun(cmd) => cmd.run(interaction, client).await,
            Self::Util(cmd) => cmd.run(interaction, client).await,
        }
    }
}
