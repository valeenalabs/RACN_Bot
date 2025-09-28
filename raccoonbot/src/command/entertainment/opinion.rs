use std::ops::Deref;
use crate::Bot;
use crate::command::Handle;
use anyhow::{Result, Context, bail};
use std::sync::{Arc, LazyLock};
use lazy_static::{lazy_static, LazyStatic};
use twilight_interactions::command::{CommandModel, CreateCommand};
use twilight_model::application::interaction::application_command::CommandData;
use twilight_model::gateway::payload::incoming::InteractionCreate;
use crate::util::Response;
use confique::Config;

#[derive(CreateCommand, CommandModel)]
#[command(
    name = "opinion",
    desc = "Raccoonbot gives you his best opinion on the subject"
)]
pub struct Command {
    /// What do you want my opinion on?
    subject: String,
}

#[derive(Config)]
struct Messages {
	message: Vec<String>,
}


impl Handle for Command {
    async fn handle(
        command: CommandData,
        interaction: &InteractionCreate,
        bot: &Arc<Bot>,
    ) -> Result<()> {
        let data = Self::from_interaction(command.into())
            .with_context(|| "Failed to parse command data")?;

	    let answers = match &mut Messages::from_file("opinion.toml") {
		    Ok(a) => &mut a.message.to_owned(),
		    Err(e) => bail!("There was an error loading 'opinion.toml': {e}")
	    };
	    
	    fastrand::shuffle(&mut *answers);
	    
	    let choice = fastrand::choice
		    (answers).unwrap();

	    let answer = format!("to the question \"{}\", i'd say {choice}", data.subject);
	    let response= interaction.clone().response().content(answer).send(bot).await;
	    Ok(response)
    }
}
