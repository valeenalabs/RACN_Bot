use twilight_http::Client as HttpClient;
#[allow(unused_imports)]
use twilight_model::channel::message::EmojiReactionType;
#[allow(unused_imports)]
use twilight_model::channel::message::{
    MessageFlags,
    component::{ActionRow, Button, ButtonStyle, Component},
};
#[allow(unused_imports)]
use twilight_model::gateway::payload::incoming::MessageCreate;
#[allow(unused_imports)]
use twilight_model::id::marker::{ChannelMarker, GuildMarker, UserMarker};

#[allow(unused)]
struct MessageBuilder {
    client: HttpClient,
}

pub fn clean_url(_url: &str) -> &str {
    _url.trim()
        .trim_start_matches("https://")
        .trim_start_matches("http://")
        .trim_start_matches("www.")
        .trim_end_matches('/')
}
