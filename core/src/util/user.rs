use crate::Bot;
use twilight_http::Client;
use twilight_model::id::Id;
use twilight_model::id::marker::{GuildMarker, UserMarker};

impl Bot {
    pub async fn get_user_nickname(&self, user_id: Id<UserMarker>) -> anyhow::Result<String> {
        const GUILD_ID: Id<GuildMarker> = Id::new(1378492371989168180);
        let user = self.http.user(user_id).await?.model().await?;
        let member = self
            .http
            .guild_member(GUILD_ID, user_id)
            .await?
            .model()
            .await?;
        if let Some(nick) = member.nick.to_owned() {
            Ok(nick)
        } else if let Some(global_name) = user.global_name.to_owned() {
            Ok(global_name)
        } else {
            Ok(user.name.to_owned())
        }
    }
}
