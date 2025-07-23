pub mod ids {
	pub mod bots {
		pub const DEV_BOT_ID: i64 = 1390147658525573220;
	}
	pub mod channels {
		pub const DEV_ADD_LINKS: i64 = 1390113377300381787;
		pub const DEV_LINK_TESTING: i64 = 1390113717823344673;
		pub const DEV_REMOVE_SITES: i64 = 1395463340826038302;
		pub const DEV_DEAD_SITES: i64 = 1395463372023009552;
	}
}

pub mod messages {
	pub mod reply_messages {
		use twilight_model::channel::message::EmojiReactionType;

		pub const DUPLICATE_TITLE: &str = "❗ Duplicate URLs detected!";
		pub const FOOTER_TEXT: &str = "I'll change this eventually, yeah...";
		pub const QUEUE_FIELD_TITLE: &str = "📋 URLs Already in Queue";
		pub const WIKI_FIELD_TITLE: &str = "📚 URLs Already in Wiki";
		pub const REMOVED_FIELD_TITLE: &str = "🗑️ URLs Already Removed";
		pub const DELETE_BUTTON_LABEL: &str = "Delete Message";
	}
}
