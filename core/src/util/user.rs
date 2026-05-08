use crate::Bot;
use twilight_model::id::Id;
use twilight_model::id::marker::{GuildMarker, UserMarker};

impl Bot {
    pub fn get_user_nickname(&self, user_id: Id<UserMarker>) -> String {
        const GUILD_ID: Id<GuildMarker> = Id::new(1378492371989168180);
        let user = self.twilight_cache.user(user_id).unwrap();
        let member = self.twilight_cache.member(GUILD_ID, user_id).unwrap();
        if let Some(nick) = member.nick.to_owned() {
            nick
        } else if let Some(global_name) = user.global_name.to_owned() {
            global_name
        } else {
            user.name.to_owned()
        }
    }
}
