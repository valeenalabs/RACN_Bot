use crate::link_module::{QueuedUrl, RemovedUrl, WikiUrl};
use std::sync::Arc;

use twilight_http::Client;
#[allow(unused_imports)]
use twilight_model::channel::message::EmojiReactionType;
#[allow(unused_imports)]
use twilight_model::channel::message::{
	component::{ActionRow, Button, ButtonStyle, Component},
	MessageFlags,
};
#[allow(unused_imports)]
use twilight_model::gateway::payload::incoming::MessageCreate;
#[allow(unused_imports)]
use twilight_model::id::marker::{ChannelMarker, GuildMarker, UserMarker};
use twilight_model::id::Id;
use twilight_util::builder::embed::{EmbedBuilder, EmbedFieldBuilder};

#[allow(unused)]
pub struct MessageBuilder<'a> {
    client: &'a Arc<Client>,
	channel: Id<ChannelMarker>,
}

impl<'a> MessageBuilder<'a> {
	pub fn new(client: &'a Arc<Client>, channel: Id<ChannelMarker>) -> Self {
		Self {
			client,
			channel,
		}
	}

	pub async fn in_queue_reply(&self, url_vec: Vec<QueuedUrl>) {
		let urls: Vec<String> = url_vec.into_iter().map(|u| u.url).collect();
		let embed = EmbedBuilder::new()
			.field(EmbedFieldBuilder::new(
				"URLs already in queue:", urls.join("\n")
			)).build();
		let _ = self.client.create_message(self.channel).embeds(&[embed]).await;
	}

	pub async fn in_wiki_reply(&self, url_vec: Vec<WikiUrl>) {
		let urls: Vec<String> = url_vec.into_iter().map(|u| u.url).collect();
		let embed = EmbedBuilder::new()
			.field(EmbedFieldBuilder::new(
				"URLs already in wiki:", urls.join("\n")
			)).build();
		let _ = self.client.create_message(self.channel).embeds(&[embed]).await;
	}
	pub async fn removed_reply(&self, url_vec: Vec<RemovedUrl>) {
		let urls: Vec<String> = url_vec.into_iter().map(|u| u.url).collect();
		let embed = EmbedBuilder::new()
			.field(EmbedFieldBuilder::new(
				"URLs previously removed:", urls.join("\n")
			)).build();
		let _ = self.client.create_message(self.channel).embeds(&[embed]).await;
	}

}



pub fn clean_url(_url: &str) -> &str {
    _url.trim()
        .trim_start_matches("https://")
        .trim_start_matches("http://")
        .trim_start_matches("www.")
        .trim_end_matches('/')
}
