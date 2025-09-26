use std::ops::Deref;
use crate::Bot;
use crate::command::Handle;
use anyhow::Context;
use std::sync::{Arc, LazyLock};
use lazy_static::{lazy_static, LazyStatic};
use twilight_interactions::command::{CommandModel, CreateCommand};
use twilight_model::application::interaction::application_command::CommandData;
use twilight_model::gateway::payload::incoming::InteractionCreate;
use crate::util::Response;

#[derive(CreateCommand, CommandModel)]
#[command(
    name = "opinion",
    desc = "Raccoonbot gives you his best opinion on the subject"
)]
pub struct Command {
    /// What do you want my opinion on?
    subject: String,
}

static OPINIONS: LazyLock<Vec<&str>> = LazyLock::new(||vec![
    "yes",
    "no",
    "mmmm",
    "consider the following...",
    "bnuuy",
    "just ask tasky",
	"don't bother",
	"can't you see that i'm busy?",
	"why do you think i have something to say about that?",
	"try asking your brother",
	"bnnuuuyyyyy",
	"what does the raccoon say? well idk",
	"i'm not sure tbh",
	"meow",
	"yeah, sure",
	"ah wtv man",
	"lol",
	"you serious?",
	"that's a terrible bad idea but wtv",
	"sure!",
	"i really like that!",
	"YYOOOOOOOOOO",
]);

impl Handle for Command {
    async fn handle(
        command: CommandData,
        interaction: &InteractionCreate,
        bot: &Arc<Bot>,
    ) -> anyhow::Result<()> {
        let data = Self::from_interaction(command.into())
            .with_context(|| "Failed to parse command data")?;

	    let choice = fastrand::choice
		    (OPINIONS.clone()).unwrap();

	    let answer = format!("to the question {}, i'd say {choice}", data.subject);
	    let response= interaction.clone().response().content(answer).send(bot).await;
	    Ok(response)
    }
}
