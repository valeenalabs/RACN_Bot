use crate::constants::*;
use crate::database::DbEntry;
use serde::Deserialize;
use std::sync::LazyLock;
use strum::{AsRefStr, Display, EnumProperty};
use twilight_model::channel::message::component::{
    Button as TwilightButton, ButtonStyle, Component,
};

pub(crate) static UI_CONFIG: LazyLock<UiConfig> = LazyLock::new(|| {
    let config_str = include_str!("../config/ui_text.toml");
    toml::from_str(config_str).expect("Failed to parse UI config")
});

#[derive(Deserialize, Debug)]
pub struct UiConfig {
    pub submission_reply: SubmissionReply,
    pub url_categories: UrlCategories,
    pub buttons: Buttons,
}

#[derive(Deserialize, Debug)]
pub struct SubmissionReply {
    pub title: String,
    pub footer: String,
}

#[derive(Deserialize, Debug)]
pub struct UrlCategories {
    pub wiki: UrlCategoryData,
    pub queue: UrlCategoryData,
    pub removed: UrlCategoryData,
}

#[derive(Deserialize, Debug)]
pub struct UrlCategoryData {
    pub field_title: String,
    pub emoji: String,
    pub needs_discord_link: bool,
}

#[derive(Deserialize, Debug)]
pub struct Buttons {
    pub delete_all: Button,
    pub delete_reply: Button,
    pub get_valid_links: Button,
}

#[derive(Deserialize, Debug)]
pub struct Button {
    pub label: String,
    pub id: String,
    pub style: String,
}

#[derive(Deserialize, Default, Debug, PartialEq, EnumProperty, AsRefStr, Display)]
pub enum UrlCategory {
    #[strum(props(db_table = "wiki_urls"), to_string = "Wiki")]
    Wiki,
    #[strum(props(db_table = "queue_urls"), to_string = "Queue")]
    Queue,
    #[strum(props(db_table = "removed_urls"), to_string = "Removed")]
    Removed,
    #[default]
    #[strum(to_string = "None")]
    None,
}

#[derive(Default, Debug, PartialEq)]
pub enum ChannelType {
    // NEW SUBMISSION
    New,
    EarlyDev,
    Removal,
    #[default]
    None,
}

#[derive(Default)]
pub enum RoleLevel {
    #[default]
    None,
    Privateer,
    Pirate,
    FirstMate,
    ChatMod,
    Celestial,
    Captain,
    Dev,
}

impl UrlCategory {
    pub fn data(&self) -> &UrlCategoryData {
        match self {
            UrlCategory::Wiki => &UI_CONFIG.url_categories.wiki,
            UrlCategory::Queue => &UI_CONFIG.url_categories.queue,
            UrlCategory::Removed => &UI_CONFIG.url_categories.removed,
            UrlCategory::None => panic!("None category has no data"),
        }
    }

    pub fn field_title(&self) -> &str {
        &self.data().field_title
    }

    pub fn needs_discord_link(&self) -> bool {
        self.data().needs_discord_link
    }

    pub fn emoji(&self) -> &str {
        &self.data().emoji
    }

    pub fn from_channel(channel_id: u64) -> Self {
        match channel_id {
            DEV_ADD_LINKS | DEV_LINK_TESTING | FMHY_ADD_LINKS | FMHY_LINK_TESTING
            | FMHY_EARLY_DEV | FMHY_NON_ENG | FMHY_NSFW_ADD_LINKS | 1407387313998139485 => Self::Queue,
            DEV_REMOVE_SITES | DEV_DEAD_SITES | FMHY_REMOVE_SITES | FMHY_DEAD_SITES
            | FMHY_NSFW_REMOVED => Self::Removed,
            _ => Self::None,
        }
    }
}

fn parse_button_style(style: &str) -> ButtonStyle {
    match style {
        "Danger" => ButtonStyle::Danger,
        "Secondary" => ButtonStyle::Secondary,
        "Primary" => ButtonStyle::Primary,
        _ => ButtonStyle::Secondary,
    }
}

fn create_button(button_config: &Button) -> Component {
    Component::Button(TwilightButton {
        custom_id: Some(button_config.id.clone()),
        disabled: false,
        label: Some(button_config.label.clone()),
        url: None,
        emoji: None,
        style: parse_button_style(&button_config.style),
        sku_id: None,
    })
}

pub fn delete_all_button() -> Component {
    create_button(&UI_CONFIG.buttons.delete_all)
}

pub fn get_valid_links_button() -> Component {
    create_button(&UI_CONFIG.buttons.get_valid_links)
}

pub trait UrlFormatter {
    fn format_for_embed(&self, category: &UrlCategory) -> Option<String>;
}

impl UrlFormatter for Vec<String> {
    fn format_for_embed(&self, category: &UrlCategory) -> Option<String> {
        if self.is_empty() {
            return None;
        }
        Some(
            self.iter()
                .map(|url| format!("• {url}"))
                .collect::<Vec<_>>()
                .join("\n"),
        )
    }
}

impl UrlFormatter for [String] {
    fn format_for_embed(&self, category: &UrlCategory) -> Option<String> {
        self.to_vec().format_for_embed(category)
    }
}

impl UrlFormatter for Vec<DbEntry> {
    fn format_for_embed(&self, category: &UrlCategory) -> Option<String> {
        if self.is_empty() {
            return None;
        }

        if category.needs_discord_link() {
            Some(
                self.iter()
                    .filter_map(|entry| {
                        match (entry.channel_id, entry.message_id) {
                            (Some(channel_id), Some(message_id)) => {
                                Some(format!(
                                    "• {} - https://discord.com/channels/{}/{}/{}",
                                    entry.url, // url is String, not Option<String>
                                    1378492371989168180u64,
                                    channel_id,
                                    message_id
                                ))
                            }
                            _ => None,
                        }
                    })
                    .collect::<Vec<String>>()
                    .join("\n"),
            )
        } else {
            Some(
                self.iter()
                    .map(|entry| format!("• {}", entry.url)) // No need for filter_map
                    .collect::<Vec<String>>()
                    .join("\n"),
            )
        }
    }
}

impl UrlFormatter for [DbEntry] {
    fn format_for_embed(&self, category: &UrlCategory) -> Option<String> {
        self.to_vec().format_for_embed(category)
    }
}
