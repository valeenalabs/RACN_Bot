use crate::link_module::{QueuedUrl, RemovedUrl, WikiUrl};
use std::sync::Arc;
use tracing::*;
use twilight_http::Client;
use twilight_model::id::Id;
use twilight_model::id::marker::{ChannelMarker, MessageMarker, UserMarker};
use twilight_util::builder::embed::{EmbedBuilder, EmbedFieldBuilder, EmbedFooterBuilder};

pub fn clean_url(_url: &str) -> &str {
    _url.trim()
        .trim_start_matches("https://")
        .trim_start_matches("http://")
        .trim_start_matches("www.")
        .trim_end_matches('/')
}

#[derive(Debug)]
pub struct UrlChannelReplyBuilder<'a> {
    client: &'a Arc<Client>,
    channel: Option<Id<ChannelMarker>>,
    user: Option<Id<UserMarker>>,
    message: Option<Id<MessageMarker>>,
    queued_urls: Vec<QueuedUrl>,
    removed_urls: Vec<RemovedUrl>,
    wiki_urls: Vec<WikiUrl>,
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

    pub fn channel(mut self, channel: Id<ChannelMarker>) -> Self {
        self.channel = Some(channel);
        self
    }

    pub fn user(mut self, user: Id<UserMarker>) -> Self {
        self.user = Some(user);
        self
    }

    pub fn message(mut self, message: Id<MessageMarker>) -> Self {
        self.message = Some(message);
        self
    }

    pub fn add_queue_urls(mut self, urls: Vec<QueuedUrl>) -> Self {
        self.queued_urls = urls;
        self
    }

    pub fn add_removed_urls(mut self, urls: Vec<RemovedUrl>) -> Self {
        self.removed_urls = urls;
        self
    }

    pub fn add_wiki_urls(mut self, urls: Vec<WikiUrl>) -> Self {
        self.wiki_urls = urls;
        self
    }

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

pub enum UrlChannelReplyReason {
    InQueue,
    Removed,
    InWiki,
}

#[allow(unused)]
pub struct UrlChannelReply<'a> {
    pub client: &'a Arc<Client>,
    pub channel: Id<ChannelMarker>,
    pub user: Id<UserMarker>,
    pub message: Id<MessageMarker>,
    pub reason: Vec<UrlChannelReplyReason>,
    pub queued_url_vec: Option<Vec<QueuedUrl>>,
    pub removed_url_vec: Option<Vec<RemovedUrl>>,
    pub in_wiki_url_vec: Option<Vec<WikiUrl>>,
}

impl<'a> UrlChannelReply<'a> {
    pub async fn send_reply(&self) {
        let title = String::from("❗ I detected some invalid URLs...");
        let footer = String::from("This is a footer.");
        let mut embed = EmbedBuilder::new()
            .title(title)
            .footer(EmbedFooterBuilder::new(footer));

        if let Some(urls) = &self.queued_url_vec {
            let url_list = urls
                .iter()
                .map(|queued_url| format!("• {}", queued_url.url))
                .collect::<Vec<String>>()
                .join("\n");
            let field = EmbedFieldBuilder::new("URLs already in queue ⬇️", url_list).build();
            embed = embed.field(field);
        }

        if let Some(urls) = &self.in_wiki_url_vec {
            let url_list = urls
                .iter()
                .map(|wiki_url| format!("• {} - {}", wiki_url.url, wiki_url.name))
                .collect::<Vec<String>>()
                .join("\n");

            let field = EmbedFieldBuilder::new("URLs already in wiki ⬇️", url_list).build();
            embed = embed.field(field);
        }

        if let Some(urls) = &self.removed_url_vec {
            let url_list = urls
                .iter()
                .map(|removed_url| format!("• {} - {:?}", removed_url.url, removed_url.reason))
                .collect::<Vec<String>>()
                .join("\n");

            let field = EmbedFieldBuilder::new("URLs previously removed ⬇️", url_list).build();
            embed = embed.field(field);
        }

        let built_embed = embed.build();

        match self
            .client
            .create_message(self.channel)
            .reply(self.message)
            .embeds(&[built_embed])
            .await
        {
            Ok(_) => info!("Reply sent successfully!"),
            Err(e) => error!("Failed to send reply: {e:?}"),
        }
    }
}
