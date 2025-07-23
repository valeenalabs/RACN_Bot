use std::iter::Map;
use std::slice::Iter;
use std::str::FromStr;
use crate::url_processor::{UrlRecord, UrlStatus};
use std::sync::Arc;
use tracing::{error, info, instrument};
use twilight_http::Client;
#[allow(unused_imports)]
use twilight_model::{
    channel::message::{
        EmojiReactionType,
        component::{ActionRow, Button, ButtonStyle, Component},
    },
    id::{
        Id,
        marker::{ChannelMarker, MessageMarker, UserMarker},
    },
};
use twilight_util::builder::embed::{EmbedBuilder, EmbedFieldBuilder, EmbedFooterBuilder};
use crate::constant::messages::reply_messages::{DELETE_BUTTON_LABEL, DUPLICATE_TITLE, FOOTER_TEXT, QUEUE_FIELD_TITLE, REMOVED_FIELD_TITLE, WIKI_FIELD_TITLE};

#[derive(Debug)]
pub struct UrlChannelReplyBuilder<'a> {
    client: &'a Arc<Client>,
    channel: Option<Id<ChannelMarker>>,
    user: Option<Id<UserMarker>>,
    message: Option<Id<MessageMarker>>,
    queued_urls: Vec<UrlRecord>,
    removed_urls: Vec<UrlRecord>,
    wiki_urls: Vec<UrlRecord>,
}

impl<'a> UrlChannelReplyBuilder<'a> {
    pub fn new(client: &'a Arc<Client>) -> Self {
        Self {
            client,
            channel: None,
            user: None,
            message: None,
            queued_urls: Vec::new(),
            removed_urls: Vec::new(),
            wiki_urls: Vec::new(),
        }
    }

	#[instrument(level = "debug")]
	pub fn channel(mut self, channel: Id<ChannelMarker>) -> Self {
        self.channel = Some(channel);
        self
    }

	#[instrument(level = "debug")]
	pub fn user(mut self, user: Id<UserMarker>) -> Self {
        self.user = Some(user);
        self
    }

	#[instrument(level = "debug")]
    pub fn message(mut self, message: Id<MessageMarker>) -> Self {
        self.message = Some(message);
        self
    }

	#[instrument(level = "debug")]
    pub fn add_queue_urls(mut self, urls: Vec<UrlRecord>) -> Self {
        self.queued_urls = urls;
        self
    }

	#[instrument(level = "debug")]
    pub fn add_removed_urls(mut self, urls: Vec<UrlRecord>) -> Self {
        self.removed_urls = urls;
        self
    }

	#[instrument(level = "debug")]
    pub fn add_wiki_urls(mut self, urls: Vec<UrlRecord>) -> Self {
        self.wiki_urls = urls;
        self
    }

	#[instrument(level = "debug")]
    pub fn build(self) -> Result<UrlChannelReply<'a>, &'static str> {
        // Make sure we have all required fields
        let channel = self.channel.ok_or("Channel is required!");
        let user = self.user.ok_or("User is required!");
        let message = self.message.ok_or("Message is required");

        // Determine reasons based on what URLs we have
        let mut reasons = Vec::new();
        if !self.queued_urls.is_empty() {
            reasons.push(UrlChannelReplyReason::InQueue);
        }
        if !self.removed_urls.is_empty() {
            reasons.push(UrlChannelReplyReason::Removed);
        }
        if !self.wiki_urls.is_empty() {
            reasons.push(UrlChannelReplyReason::InWiki);
        }

        Ok(UrlChannelReply {
            client: self.client,
            channel: channel?,
            user: user?,
            message: message?,
            reason: reasons,
            queued_url_vec: if self.queued_urls.is_empty() {
                None
            } else {
                Some(self.queued_urls)
            },
            removed_url_vec: if self.removed_urls.is_empty() {
                None
            } else {
                Some(self.removed_urls)
            },
            in_wiki_url_vec: if self.wiki_urls.is_empty() {
                None
            } else {
                Some(self.wiki_urls)
            },
        })
    }
}

#[derive(Debug)]
pub enum UrlChannelReplyReason {
    InQueue,
    Removed,
    InWiki,
}

#[derive(Debug)]
#[allow(unused)]
pub struct UrlChannelReply<'a> {
    pub client: &'a Arc<Client>,
    pub channel: Id<ChannelMarker>,
    pub user: Id<UserMarker>,
    pub message: Id<MessageMarker>,
    pub reason: Vec<UrlChannelReplyReason>,
    pub queued_url_vec: Option<Vec<UrlRecord>>,
    pub removed_url_vec: Option<Vec<UrlRecord>>,
    pub in_wiki_url_vec: Option<Vec<UrlRecord>>,
}

impl<'a> UrlChannelReply<'a> {
	fn format_url_list(&self, urls: &[UrlRecord]) -> String {
		urls.iter()
		    .map(|url| {
			    match url.status.as_ref() {
				    "queue_urls" => format!("• {:?}", url.url),
				    "wiki_urls" => format!("• {:?} - {}", url.url, url.status.display_name()),
				    "removed_urls" => format!(
					    "• {:?} - {:?}\nContext: {}",
					    url.url,
					    url.status.submission_url(),
					    url.status.submission_reason()
				    ),
				    _ => format!("• {:?} - Unknown status", url.url),
			    }
		    })
		    .collect::<Vec<String>>()
		    .join("\n")
	}

    #[instrument(level = "debug")]
    pub async fn send_reply(&self) {
        let mut embed = EmbedBuilder::new()
            .title(DUPLICATE_TITLE)
            .footer(EmbedFooterBuilder::new(FOOTER_TEXT));

	    // Embed builder for when URLs are in queue
        if let Some(urls) = &self.queued_url_vec {
            let url_list = self.format_url_list(urls);
            let field = EmbedFieldBuilder::new(QUEUE_FIELD_TITLE, url_list).build();
            embed = embed.field(field);
        }

	    // Embed builder for when URLs are on wiki
        if let Some(urls) = &self.in_wiki_url_vec {
            let url_list = self.format_url_list(urls);
            let field = EmbedFieldBuilder::new(WIKI_FIELD_TITLE, url_list).build();
            embed = embed.field(field);
        }

	    // Embed builder for when URLs are removed / dead
        if let Some(urls) = &self.removed_url_vec {
            let url_list = self.format_url_list(urls);
            let field = EmbedFieldBuilder::new(REMOVED_FIELD_TITLE, url_list).build();
            embed = embed.field(field);
        }

        let built_embed = embed.build();

        let delete_btn_emoji = EmojiReactionType::Unicode {
            name: "❌".parse().unwrap(),
        };

	    // Builder for the 'X' button
        let delete_btn = Component::ActionRow(ActionRow {
            components: Vec::from([Component::Button(Button {
                custom_id: Some("remove_message".to_owned()),
                disabled: false,
                label: Some(DELETE_BUTTON_LABEL.parse().unwrap()),
                emoji: Some(delete_btn_emoji),
                style: ButtonStyle::Primary,
                url: None,
                sku_id: None,
            })]),
        });

        match self
            .client
            .create_message(self.channel)
            .reply(self.message)
            .embeds(&[built_embed])
            .components(&[delete_btn])
            .await
        {
            Ok(_) => info!("Reply sent successfully!"),
            Err(e) => error!("Failed to send reply: {e:?}"),
        }
    }

	async fn url_submission_reply(&self) {

	}

	async fn url_removal_reply(&self) {

	}


}
