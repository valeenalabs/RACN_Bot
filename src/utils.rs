use std::sync::Arc;
use tracing::{error, info};
use twilight_http::Client;
use twilight_model::id::Id;
use twilight_model::id::marker::{ChannelMarker, MessageMarker};

pub fn clean_url(_url: &str) -> &str {
    _url.trim()
        .trim_start_matches("https://")
        .trim_start_matches("http://")
        .trim_start_matches("www.")
        .trim_end_matches('/')
}

pub async fn delete_message(client: &Arc<Client>, channel: Id<ChannelMarker>,  msg: Id<MessageMarker>) {
	match client.delete_message(channel, msg).await {
		Ok(..) => {
			info!("Message {msg} deleted");
		}
		Err(e) => {
			error!("Error while deleting {msg}: {e:?}")
		}
	}
}
