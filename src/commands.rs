use twilight_interactions::command::{
	CommandModel, CreateCommand, ResolvedUser
};

#[derive(CommandModel, CreateCommand)]
#[command(name = "hello", desc = "Say Hello")]
struct HelloCommand {
	/// The message to send
	message: String,
	/// The user to send the message to
	user: Option<ResolvedUser>
}

