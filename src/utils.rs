use twilight_http::Client;
use std::sync::Arc;
use twilight_model::id::{Id as TwilightID, Id};
use twilight_model::id::marker::{ChannelMarker, MessageMarker, UserMarker};
use twilight_util::builder::embed::ImageSource;
use crate::Service;

pub async fn delete_message(
	service: Arc<Service>,
	channel_id: impl Into<TwilightID<ChannelMarker>>,
	message_id: impl Into<TwilightID<MessageMarker>>
) {
	let channel_id = channel_id.into();
	let message_id = message_id.into();

	if let Err(e) = service.http.delete_message(channel_id, message_id).await {
		tracing::error!("Error while deleting message {message_id} in {channel_id}!\n{e}")
	}
}

// Returns an ImageSource from the user avatar
pub async fn get_avatar_url(http: Arc<Client>, user_id: impl Into<TwilightID<UserMarker>>) ->
                                                                                      ImageSource {
	let user_id = user_id.into();
	let user = http.user(user_id).await.unwrap().model().await.expect("Error while creating \
	user reference!");
	let image_hash = user.avatar.expect("Error while creating the image hash!");
	let image_url = format!("https://cdn.discordapp.com/avatars/{}/{image_hash}.png", user_id.get());
	ImageSource::url(image_url).unwrap()
}

pub async fn get_display_name(http: Arc<Client>, user_id: impl Into<TwilightID<UserMarker>>) ->
                                                                                             String {
	let user_id = user_id.into();
	let user = http.user(user_id).await.unwrap().model().await.unwrap();
	user.global_name.unwrap()
}