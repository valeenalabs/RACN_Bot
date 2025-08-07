use std::sync::LazyLock;
use serde::Deserialize;
use strum::{AsRefStr, Display, EnumProperty};
use twilight_model::channel::message::component::{Button as TwilightButton, ButtonStyle, Component};
use crate::db_operations::DbEntry;
use crate::constants::*;

// Updated to use std::sync::LazyLock instead of deprecated once_cell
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

#[derive(Deserialize, Default, Debug, PartialEq, Eq, Hash, EnumProperty, AsRefStr, Display)]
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
	Dev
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
			DEV_ADD_LINKS | DEV_LINK_TESTING | FMHY_ADD_LINKS| FMHY_LINK_TESTING | FMHY_EARLY_DEV
			| FMHY_NON_ENG | FMHY_NSFW_ADD_LINKS => Self::Queue,
			DEV_REMOVE_SITES | DEV_DEAD_SITES | FMHY_REMOVE_SITES | FMHY_DEAD_SITES | 
			FMHY_NSFW_REMOVED => Self::Removed,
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
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any;
    fn as_any(&self) -> &dyn std::any::Any;
}

impl UrlFormatter for Vec<String> {
	fn format_for_embed(&self, category: &UrlCategory) -> Option<String> {
		if self.is_empty() {
			 return None
		}
		let mut result = String::new();
		let mut count = 0;
		for url in self {
			let line = format!("• {url}\n");
			if result.len() + line.len() > 1000 {
				if count < self.len() {
					result.push_str(&format!("... and {} more", self.len() - count));
				}
				break;
			}
			result.push_str(&line);
			count += 1;
		}
		Some(result.trim_end().to_string())
	}

	fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
		self
	}

	fn as_any(&self) -> &dyn std::any::Any {
		self
	}
}

impl UrlFormatter for Vec<DbEntry> {
	fn format_for_embed(&self, category: &UrlCategory) -> Option<String> {
		if self.is_empty() {
			return None;
		}

		let mut result = String::new();
		let mut count = 0;

		for entry in self {
			let line = if category.needs_discord_link() {
				match (entry.guild_id, entry.channel_id, entry.message_id) {
					(Some(guild_id), Some(channel_id), Some(message_id)) => {
						format!("• {} - https://discord.com/channels/{}/{}/{}\n",
							entry.url, guild_id, channel_id, message_id)
					}
					_ => continue,
				}
			} else {
				format!("• {}\n", entry.url)
			};

			if result.len() + line.len() > 1000 {
				if count < self.len() {
					result.push_str(&format!("... and {} more", self.len() - count));
				}
				break;
			}
			result.push_str(&line);
			count += 1;
		}

		Some(result.trim_end().to_string())
	}

	fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
		self
	}

	fn as_any(&self) -> &dyn std::any::Any {
		self
	}
}









