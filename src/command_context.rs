use anyhow::Result;
use twilight_http::Client;
use twilight_model::{
    application::interaction::Interaction,
    channel::message::Embed,
    http::interaction::{InteractionResponse, InteractionResponseType},
};
use twilight_util::builder::InteractionResponseDataBuilder;

pub struct CommandContext<'a> {
	pub interaction: &'a Interaction,
	pub client: &'a Client,
}

impl <'a> CommandContext<'a> {
	pub fn new(interaction: &'a Interaction, client: &'a Client) -> Self {
		Self { interaction, client}
	}

	pub async fn respond_embed(&self, embed: Embed) -> Result<()> {
		let data = InteractionResponseDataBuilder::new()
			.embeds([embed])
			.build();
		self.send_response(data).await
	}

	pub async fn respond_content(&self, content: impl Into<String>) -> Result<()> {
		let data = InteractionResponseDataBuilder::new()
			.content(content.into())
			.build();
		self.send_response(data).await
	}

	async fn send_response(&self, data:
	twilight_model::http::interaction::InteractionResponseData) -> Result<()> {
		let response = InteractionResponse {
			kind: InteractionResponseType::ChannelMessageWithSource,
			data: Some(data)
		};

		self.client
			.interaction(self.interaction.application_id)
			.create_response(self.interaction.id, &self.interaction.token, &response)
			.await?;

		Ok(())
	}

}