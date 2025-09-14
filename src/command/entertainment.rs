use twilight_interactions::command::{CommandModel, CreateCommand};

pub mod drama;
pub mod piracy;
pub mod wordcloud;

#[derive(CommandModel, CreateCommand)]
#[command(name = "drama", desc = "Some juicy drama...")]
pub struct DramaCommand;

#[derive(CreateCommand, CommandModel)]
#[command(name = "piracy", desc = "The original piracy drama")]
pub struct PiracyCommand;

#[derive(CommandModel, CreateCommand)]
#[command(
    name = "wordcloud",
    desc = "Generate word cloud from channel's message history"
)]
pub struct WordCloudCommand {
    /// Number of messages to include (default: 75, max: 200)
    #[command(min_value = 10, max_value = 200)]
    messages: Option<i64>,
}
