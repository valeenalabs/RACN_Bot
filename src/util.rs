use std::sync::Arc;
use twilight_model::id::{Id as TwilightID};
use twilight_model::id::marker::{ChannelMarker, MessageMarker, UserMarker};
use twilight_util::builder::embed::ImageSource;
use crate::context::Context;

// Util method to delete message easily
pub async fn delete_message(
	ctx: Arc<Context>,
	channel_id: impl Into<TwilightID<ChannelMarker>>,
	message_id: impl Into<TwilightID<MessageMarker>>
) {
	let channel_id = channel_id.into();
	let message_id = message_id.into();

	if let Err(e) = ctx.http.delete_message(channel_id, message_id).await {
		tracing::error!("Error while deleting message {message_id} in {channel_id}!\n{e}")
	}
}

// Returns an ImageSource from the user avatar
pub async fn get_avatar_url(ctx: Arc<Context>, user_id: impl Into<TwilightID<UserMarker>>) ->
                                                                                      ImageSource {
	let user_id = user_id.into();
	let user = ctx.http.user(user_id).await.unwrap().model().await.expect("Error while creating \
	user reference!");
	let image_hash = user.avatar.expect("Error while creating the image hash!");
	let image_url = format!("https://cdn.discordapp.com/avatars/{}/{image_hash}.png", user_id.get());
	ImageSource::url(image_url).unwrap()
}

// Util method to get the display name of a user
pub async fn get_display_name(ctx: Arc<Context>, user_id: impl Into<TwilightID<UserMarker>>) ->
                                                                                             String {
	let user_id = user_id.into();
	let user = ctx.http.user(user_id).await.unwrap().model().await.unwrap();
	user.global_name.unwrap()
}

pub fn clean_url(url: &str) -> &str {
	url.trim()
	   .trim_start_matches("https://")
	   .trim_start_matches("http://")
	   .trim_start_matches("www.")
	   .trim_end_matches('/')
}