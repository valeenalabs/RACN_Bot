pub mod constants {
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

pub mod helpers {
	use crate::utils::constants::channels::{DEV_ADD_LINKS, DEV_DEAD_SITES, DEV_LINK_TESTING, DEV_REMOVE_SITES};
	use strum::{AsRefStr, EnumProperty, EnumString};
	use twilight_model::id::marker::ChannelMarker;
	use twilight_model::id::Id;

	#[derive(Default, Debug, PartialEq, AsRefStr, EnumProperty, EnumString)]
	pub enum SubmissionType {
		// NEW SUBMISSION
		#[default]
		#[strum(props(
			Title = "Duplicate URLs found!",
			QueueFieldTitle = "📋 URLs Already in Queue",
			WikiFieldTitle =
		"📚 URLs Already Present in Wiki",
			RemovedFieldTitle = "🗑️ URLs Removed"))]
		New,
		//
		// REMOVAL SUBMISSION
		#[strum(props(
			Title = "❗ Warning! Is this intended?",
			QueueFieldTitle = "URLs currently \
		in queue!\nDo you want to remove them from it?",
			WikiFieldTitle = "URLs present in the \
		wiki\nAre you asking for their \
		removal?",
			RemovedFieldTitle = "URLs already removed!\nDo you want to add more information?"))]
		Removal
	}

	impl SubmissionType {
		pub fn get(channel: Id<ChannelMarker>) -> Option<SubmissionType> {
			if channel == DEV_ADD_LINKS || channel == DEV_LINK_TESTING {
				Some(SubmissionType::New)
			} else if channel == DEV_REMOVE_SITES || channel == DEV_DEAD_SITES {
				Some(SubmissionType::Removal)
			} else {
				None
			}
		}
	}
}


