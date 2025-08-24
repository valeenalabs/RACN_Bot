use crate::Context;
use crate::config::{
    UI_CONFIG, UrlCategory, UrlFormatter, delete_all_button, get_valid_links_button,
};
use crate::database::{DbEntry, find_url_entry, insert};
use anyhow::Result;
use regex::Regex;
use std::sync::Arc;
use tracing::error;
use twilight_http::request::channel::reaction::RequestReactionType;
use twilight_model::{channel::message::Component, channel::message::component::ActionRow, id::Id};
use twilight_util::builder::embed::{EmbedBuilder, EmbedFieldBuilder, EmbedFooterBuilder};

///
///
/// # Arguments
///
/// * `ctx`: `Arc<Context>`
/// * `message_data`:
///
/// returns: ()
///
/// # Examples
///
/// ```
///
/// ```
// this method is called by the event handler when a new message is created in the
// submissions channels
pub async fn handle_new_submission(
    ctx: Arc<Context>,
    channel_id: u64,
    message_id: u64,
    content: String,
) -> Result<()> {
    let Some(urls) = extract_urls(content) else {
        return Ok(());
    };

    let mut wiki_urls = Vec::new();
    let mut queue_entries = Vec::new();
    let mut removed_entries = Vec::new();
    let mut new_entries = Vec::new();

    for url in urls {
        match find_url_entry(&ctx, &url).await {
            Ok(Some((UrlCategory::Wiki, _))) => {
                wiki_urls.push(url);
            }
            Ok(Some((UrlCategory::Queue, db_entry))) => {
                queue_entries.push(db_entry);
            }
            Ok(Some((UrlCategory::Removed, db_entry))) => {
                removed_entries.push(db_entry);
            }
            _ => {
                // Valid URL - create entry for queue
                let db_entry = DbEntry::new()
                    .with_url(url)
                    .with_channel_id(channel_id)
                    .with_message_id(message_id);

                new_entries.push(db_entry);
            }
        }
    }

    if !queue_entries.is_empty() | !removed_entries.is_empty() | !wiki_urls.is_empty() {
        let emoji = RequestReactionType::Unicode { name: "⚠️" };
        if let Err(e) = ctx
            .http
            .create_reaction(Id::new(channel_id), Id::new(message_id), &emoji)
            .await
        {
            error!("Failed to send reaction warning reaction: {}", e);
        }
        // Send reply
        if let Err(e) = reply(
            ctx.clone(),
            channel_id,
            message_id,
            &queue_entries,
            &removed_entries,
            &wiki_urls,
        )
        .await
        {
            error!("Failed to send reply: {}", e);
        }
    } else if !new_entries.is_empty() {
        ctx.store_valid_urls(
            message_id,
            new_entries
                .iter()
                .filter_map(|e| Option::from(e.url.clone()))
                .collect(),
        )
        .await;

        if let Err(e) = insert(ctx.clone(), new_entries, UrlCategory::Queue).await {
            error!("Failed to insert valid URLs: {}", e);
        }
        let emoji = RequestReactionType::Unicode { name: "✅" };
        if let Err(e) = ctx
            .http
            .create_reaction(Id::new(channel_id), Id::new(message_id), &emoji)
            .await
        {
            error!("Failed to create reaction check mark reaction: {}", e);
        }
    }

    Ok(())
}

pub async fn reply(
    ctx: Arc<Context>,
    channel_id: u64,
    message_id: u64,
    queue_entries: &[DbEntry],
    removed_entries: &[DbEntry],
    wiki_urls: &[String],
) -> Result<(), Box<dyn std::error::Error>> {
    let mut embed = EmbedBuilder::new()
        .title(&UI_CONFIG.submission_reply.title)
        .footer(EmbedFooterBuilder::new(&UI_CONFIG.submission_reply.footer));

    // Add wiki field if we have wiki URLs
    if let Some(formatted) = wiki_urls.format_for_embed(&UrlCategory::Wiki) {
        let field = EmbedFieldBuilder::new(UrlCategory::Wiki.field_title(), formatted).build();
        embed = embed.field(field);
    }

    // Add queue field if we have queue entries
    if let Some(formatted) = queue_entries.format_for_embed(&UrlCategory::Queue) {
        let field = EmbedFieldBuilder::new(UrlCategory::Queue.field_title(), formatted).build();
        embed = embed.field(field);
    }

    // Add removed field if we have removed entries
    if let Some(formatted) = removed_entries.format_for_embed(&UrlCategory::Removed) {
        let field = EmbedFieldBuilder::new(UrlCategory::Removed.field_title(), formatted).build();
        embed = embed.field(field);
    }

    // Buttons
    let mut components = vec![delete_all_button()];
    if ctx.get_valid_urls(message_id).await.is_some() {
        components.push(get_valid_links_button());
    }

    // Send message
    ctx.http
        .create_message(Id::new(channel_id))
        .reply(Id::new(message_id))
        .embeds(&[embed.build()])
        .components(&[Component::ActionRow(ActionRow { components })])
        .await?;

    Ok(())
}

fn extract_urls(msg_content: String) -> Option<Vec<String>> {
    let url_regexes = [
        Regex::new(r"https?://\S{3,}").unwrap(), // Minimum 3 chars after
        // protocol
        Regex::new(r"(?i)\bwww\.[a-zA-Z0-9.-]+\.[a-z]{2,}\b").unwrap(),
        Regex::new(r"(?i)\b[a-zA-Z0-9.-]+\.[a-z]{2,}\b").unwrap(),
    ];

    if !url_regexes.iter().any(|regex| regex.is_match(&msg_content)) {
        //  info!("Invalid URLs in message: \n{msg_content}");
        return None;
    }

    let mut found_urls: Vec<String> = Vec::new();

    for regex in url_regexes.iter() {
        for capture in regex.find_iter(msg_content.as_ref()) {
            let cleaned_url = clean_url(capture.as_str());
            found_urls.push(cleaned_url.to_string())
        }
    }
    found_urls.sort();
    found_urls.dedup();

    // info!("Valid URL(s) found: {found_urls:?}");

    Some(found_urls)
}

pub mod wiki_urls {
    use crate::config::UrlCount;
    use crate::{Context, database};
    use pulldown_cmark::{Event, HeadingLevel, Parser, Tag, TagEnd};
    use std::collections::HashSet;
    use std::sync::Arc;
    use tracing::{debug, error, info};
    use uuid::Uuid;

    #[derive(Hash, PartialOrd, PartialEq, Ord, Eq, Debug, Clone)]
    pub struct WikiUrl {
        pub uuid: Uuid,
        pub url: String,
        pub name: String,
        pub category: String,
        pub sub_category: String,
        pub is_starred: bool,
        pub is_index: bool,
        pub is_list: bool,
    }

    impl WikiUrl {
        pub fn new(
            uuid: Uuid,
            url: String,
            name: String,
            category: String,
            sub_category: String,
            is_starred: bool,
            is_index: bool,
            is_list: bool,
        ) -> WikiUrl {
            WikiUrl {
                uuid,
                url,
                name,
                category,
                sub_category,
                is_starred,
                is_index,
                is_list,
            }
        }
    }

    pub struct WikiUrlFetcher;

    impl WikiUrlFetcher {
        pub async fn start_fetching(ctx: Arc<Context>) -> anyhow::Result<()> {
            let md_file = reqwest::get("https://api.fmhy.net/single-page")
                .await?
                .text()
                .await?;
            let all_links = Self::process_md_file(md_file.as_str()).await?;
            database::insert_wiki_urls(&ctx, all_links.clone()).await?;
            UrlCount::update_count(all_links.len()).await?;

            Ok(())
        }

        async fn process_md_file(content: &str) -> anyhow::Result<HashSet<WikiUrl>> {
            let parser = Parser::new(content);
            let mut links = HashSet::new();
            let mut current_h1 = String::new();
            let mut current_h2 = String::new();
            let mut bold_depth: i32 = 0;
            let mut current_text = String::new();
            let mut pending_link: Option<String> = None;
            // Track text accumulated outside of links to capture emoji prefixes
            let mut accumulated_text = String::new();
            // Track if we're currently inside a heading to handle text accumulation properly
            let mut in_heading = false;

            for event in parser {
                match event {
                    Event::Start(Tag::Heading {
                        level: HeadingLevel::H1,
                        ..
                    }) => {
                        current_text.clear();
                        in_heading = true;
                    }
                    Event::Start(Tag::Heading {
                        level: HeadingLevel::H2,
                        ..
                    }) => {
                        current_text.clear();
                        in_heading = true;
                    }
                    Event::End(TagEnd::Heading(HeadingLevel::H1)) => {
                        current_h1 = current_text.clone();
                        current_text.clear();
                        in_heading = false;
                        // Clear accumulated text when we finish processing a heading
                        accumulated_text.clear();
                    }
                    Event::End(TagEnd::Heading(HeadingLevel::H2)) => {
                        current_h2 = current_text.clone();
                        current_text.clear();
                        in_heading = false;
                        // Clear accumulated text when we finish processing a heading
                        accumulated_text.clear();
                    }
                    Event::Start(Tag::Strong) => {
                        bold_depth += 1;
                        current_text.clear();
                    }
                    Event::End(TagEnd::Strong) => {
                        bold_depth = bold_depth.saturating_sub(1);
                    }
                    Event::Start(Tag::Link { dest_url, .. }) => {
                        pending_link = Some(dest_url.to_string());
                        current_text.clear();
                    }
                    Event::End(TagEnd::Link) => {
                        if let Some(url) = pending_link.take() {
                            // Combine accumulated text (which may contain emojis) with link text
                            let full_text = format!("{}{}", accumulated_text, current_text);

                            let (is_starred, is_index, is_list) = if bold_depth > 0 {
                                (
                                    // Check both accumulated text and current text for emoji prefixes
                                    full_text.contains('⭐') || accumulated_text.contains('⭐'),
                                    full_text.contains('🌐') || accumulated_text.contains('🌐'),
                                    full_text.contains("↪️") || accumulated_text.contains("↪️"),
                                )
                            } else {
                                (false, false, false)
                            };

                            links.insert(WikiUrl::new(
                                Uuid::new_v4(),
                                url,
                                current_text.clone(), // Keep original link text clean
                                current_h1.clone(),
                                current_h2.clone(),
                                is_starred,
                                is_index,
                                is_list,
                            ));
                        }
                        current_text.clear();
                        // Clear accumulated text after processing a link
                        accumulated_text.clear();
                    }
                    Event::Text(text) => {
                        if in_heading {
                            // We're inside a heading, accumulate to current_text for heading processing
                            current_text.push_str(&text);
                        } else if pending_link.is_some() {
                            // We're inside a link, accumulate to current_text
                            current_text.push_str(&text);
                        } else {
                            // We're outside a link and not in a heading, accumulate to track emojis
                            accumulated_text.push_str(&text);
                        }
                    }
                    _ => {}
                }
            }
            Ok(links)
        }
    }
}

pub fn clean_url(url: &str) -> &str {
    url.trim()
        .trim_start_matches("https://")
        .trim_start_matches("http://")
        .trim_start_matches("www.")
        .trim_end_matches('/')
}
