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
    "you should ask <@207189635598647298>",
    "i'm eating it right now",
	"i'm hungry",
	"but val wont be happy",
    "https://tenor.com/view/hatsune-miku-wave-hello-gif-5416062270938652856",
    "https://tenor.com/view/val-valeena-valeenaland-quebec-gif-10067014815223178344",
    "https://tenor.com/view/i-tried-so-hard-and-got-so-far-but-in-the-end-it-doesn%27t-even\
    -matter-i-had-to-fall-to-lose-it-all-bnuuy-gif-15256938054222636262",
    "https://media.discordapp.net/attachments/1035644670287564812/1365485476449878066/bugyy.gif",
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

	    let answer = format!("to the question \"{}\", i'd say {choice}", data.subject);
	    let response= interaction.clone().response().content(answer).send(bot).await;
	    Ok(response)
    }
}
