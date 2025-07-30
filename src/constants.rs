use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use once_cell::sync::Lazy;
use strum::{AsRefStr, EnumProperty, EnumString};
use tokio::sync::RwLock;

type DeletionWhitelistMap = Arc<RwLock<HashSet<i64>>>;
pub(crate) static DELETION_WHITELIST: Lazy<DeletionWhitelistMap> = Lazy::new( ||
	Arc::new(RwLock::new(HashSet::new())));

type ValidUrlsMap = Arc<RwLock<HashMap<i64, Vec<String>>>>;
pub(crate) static VALID_URLS_MESSAGE: Lazy<ValidUrlsMap> = Lazy::new( || Arc::new
	(RwLock::new(HashMap::new())));

pub mod bots {
    pub const DEV_BOT_ID: i64 = 1390147658525573220;
}
pub mod channels {
    pub const DEV_ADD_LINKS: i64 = 1390113377300381787;
    pub const DEV_LINK_TESTING: i64 = 1390113717823344673;
    pub const DEV_REMOVE_SITES: i64 = 1395463340826038302;
    pub const DEV_DEAD_SITES: i64 = 1395463372023009552;
}

#[derive(Default, Debug, PartialEq, AsRefStr, EnumProperty, EnumString)]
pub enum SubmissionType {
    // NEW SUBMISSION
    #[strum(props(
        Title = "⚠️ Invalid Links Were Found!",
        QueueFieldTitle = "📋 Links already in queue ⬇️",
        WikiFieldTitle = "📚 Link(s) already present in the wiki ⬇️",
        RemovedFieldTitle = "🗑️ Previously removed links ⬇️"
    ))]
    New,
    //
    // REMOVAL SUBMISSION
    #[strum(props(
        Title = "❗ Warning!",
        QueueFieldTitle = "Links already in queue!\nDo you want to remove them from it?",
        WikiFieldTitle = "Link(s) already present in the wiki\nAre you asking for their removal?",
        RemovedFieldTitle = "Link(s) previously removed\nDo you want to add more information?"
    ))]
    Removal,
    #[default]
    None,
}

pub trait MessageProvider {
    fn get_title(&self) -> &str;
    fn get_queue_field_title(&self) -> &str;
    fn get_wiki_field_title(&self) -> &str;
    fn get_removed_field_title(&self) -> &str;
}

impl MessageProvider for SubmissionType {
    fn get_title(&self) -> &str {
        self.get_str("Title").unwrap_or_default()
    }
    fn get_queue_field_title(&self) -> &str {
        self.get_str("QueueFieldTitle").unwrap_or_default()
    }
    fn get_wiki_field_title(&self) -> &str {
        self.get_str("WikiFieldTitle").unwrap_or_default()
    }
    fn get_removed_field_title(&self) -> &str {
        self.get_str("RemovedFieldTitle").unwrap_or_default()
    }
}

impl SubmissionType {
    pub fn get(channel: i64) -> SubmissionType {
        if channel == self::channels::DEV_ADD_LINKS || channel == self::channels::DEV_LINK_TESTING {
            SubmissionType::New
        } else if channel == self::channels::DEV_REMOVE_SITES || channel ==
	        self::channels::DEV_DEAD_SITES {
            SubmissionType::Removal
        } else {
            SubmissionType::None
        }
    }
}
