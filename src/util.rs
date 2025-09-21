use crate::Bot;
use std::sync::Arc;
use twilight_model::id::Id as TwilightID;
use twilight_util::builder::embed::ImageSource;

mod guild_ext;
pub mod interaction_ext;
mod member_ext;
pub mod user_ext;

pub async fn get_avatar_url(bot: &Arc<Bot>, user_id: u64) -> ImageSource {
    let user = bot
        .http
        .user(TwilightID::new(user_id))
        .await
        .unwrap()
        .model()
        .await
        .expect(
            "Error \
		while creating \
	user reference!",
        );
    let image_hash = user.avatar.expect("Error while creating the image hash!");
    let image_url = format!(
        "https://cdn.discordapp.com/avatars/{}/{image_hash}.png",
        user_id
    );
    ImageSource::url(image_url).unwrap()
}
