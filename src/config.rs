use serde::{Deserialize, Serialize};
use std::sync::LazyLock;
use strum::{AsRefStr, Display, EnumProperty};
use tokio::sync::RwLock;
use twilight_model::channel::message::component::{
    Button as TwilightButton, ButtonStyle, Component,
};
pub(crate) static UI_CONFIG: LazyLock<UiConfig> = LazyLock::new(|| {
    let config_str = include_str!("../config/ui_text.toml");
    toml::from_str(config_str).expect("Failed to parse UI config")
});

static PIRACY_DRAMA: LazyLock<PiracyDrama> = LazyLock::new(|| {
    let drama_str = include_str!("../config/piracy_drama.json");
    serde_json::from_str(drama_str).expect("Failed to parse piracy_drama.json")
});


#[derive(Deserialize, Debug)]
pub struct PiracyDrama {
    people: Vec<String>,
    servers: Vec<String>,
    bsoftware: Vec<String>,
    phrases: Vec<String>,
}

impl PiracyDrama {
    pub fn generate_drama() -> String {
        let phrase = &PIRACY_DRAMA.phrases[fastrand::usize(..PIRACY_DRAMA.phrases.len())];
        let mut result = phrase.clone();

        // Replace each %s with a different random server
        while let Some(pos) = result.find("%s") {
            let server = Self::generate_server();
            result.replace_range(pos..pos + 2, server);
        }

        // Replace each %p with a different random person
        while let Some(pos) = result.find("%p") {
            let person = Self::generate_people();
            result.replace_range(pos..pos + 2, person);
        }

        // Replace each %b with a different random software
        while let Some(pos) = result.find("%b") {
            let software = Self::generate_bsoftware();
            result.replace_range(pos..pos + 2, software);
        }

        result
    }

    fn generate_people() -> &'static str {
        let people_vec = &PIRACY_DRAMA.people;
        let rand = fastrand::usize(..people_vec.len());
        people_vec[rand].as_str()
    }

    fn generate_server() -> &'static str {
        let server_vec = &PIRACY_DRAMA.servers;
        let rand = fastrand::usize(..server_vec.len());
        server_vec[rand].as_str()
    }

    fn generate_bsoftware() -> &'static str {
        let bloatware_vec = &PIRACY_DRAMA.bsoftware;
        let rand = fastrand::usize(..bloatware_vec.len());
        bloatware_vec[rand].as_str()
    }
}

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

#[allow(unused)]
#[derive(Deserialize, Debug)]
pub struct UrlCategoryData {
    pub field_title: String,
    pub emoji: String,
    pub needs_discord_link: bool,
}

#[allow(unused)]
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

#[allow(unused)]
#[derive(Default, Debug, PartialEq)]
pub enum ChannelType {
    // NEW SUBMISSION
    New,
    EarlyDev,
    Removal,
    #[default]
    None,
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