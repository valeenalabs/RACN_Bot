use crate::commands::{CommandRunner, send_response};
use crate::Context;
use anyhow::Result;
use std::sync::Arc;
use twilight_interactions::command::{CommandModel, CreateCommand};
use twilight_model::gateway::payload::incoming::InteractionCreate;

#[derive(CommandModel, CreateCommand, Debug)]
#[command(
    name = "validate",
    desc = "Check the validity of a link with an ephemeral answer"
)]
#[allow(dead_code)]
pub struct VerifyLinkCommand;

impl CommandRunner for VerifyLinkCommand {
    async fn run(&self, interaction: InteractionCreate, ctx: Arc<Context>) -> Result<()> {
        let content = "placeholder content";

        send_response(interaction, ctx, content, true).await
    }
}