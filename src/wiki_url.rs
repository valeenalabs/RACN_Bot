use crate::utils::clean_url;
use pulldown_cmark::{Event, Parser, Tag, TagEnd};
use regex::Regex;
use std::thread::current;
use tracing::log::info;

#[derive(Clone)]
pub struct WikiUrlResult {
    pub url: String,
    pub name: String,
}

impl WikiUrlResult {
    pub async fn new(url: String, name: String) -> Self {
        Self { url, name }
    }
}

pub struct WikiUrlProcessor {}

impl WikiUrlProcessor {
    pub async fn pull_wiki_urls() -> anyhow::Result<Vec<WikiUrlResult>> {
        let file = reqwest::get("https://api.fmhy.net/single-page")
            .await?
            .text()
            .await?;
        let parser = Parser::new(&file);
        let mut result: Vec<WikiUrlResult> = Vec::new();
        let mut url = String::new();
        let mut url_text = String::new();
        let mut in_link = false;

        for event in parser {
            match event {
                Event::Start(Tag::Link { dest_url, .. }) => {
                    url = dest_url.to_string();
                    url_text.clear();
                    in_link = true;
                }
                Event::End(TagEnd::Link) => {
                    if in_link {
                        in_link = false;
                        let clean_url = clean_url(&url);
                        let wiki_url =
                            WikiUrlResult::new(clean_url.to_string(), url_text.clone()).await;
                        info!("{} : {}", wiki_url.url, wiki_url.name);
                        result.push(wiki_url);
                    }
                }
                Event::Text(text) if in_link => {
                    url_text.push_str(&text);
                }
                _ => {}
            }
        }
        info!("Number of links parsed: {}", result.len());
        Ok(result)
    }

    fn clean_md_text(text: &str) -> String {
        text.replace("**", "") // Remove bold
            .replace("*", "") // Remove italic
            .replace("`", "") // Remove code
            .replace("_", "") // Remove underline
            .replace("~~", "") // Remove strikethrough
            .trim()
            .to_string()
    }
}
