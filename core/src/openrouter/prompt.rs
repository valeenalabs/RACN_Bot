use crate::cache::cached_message::CachedMessage;
use crate::openrouter::controller::MessageReply;

pub fn build_prompt(message: &CachedMessage) -> String {
    format!(
        "[{timestamp}] [{userid} | {name}] {content}",
        timestamp = chrono::Local::now(),
        userid = message.author.id,
        name = message
            .author
            .global_name
            .clone()
            .unwrap_or_else(|| message.author.name.clone()),
        content = message.content
    )
}

pub fn build_prompt_with_reply(message: &CachedMessage, reply: &MessageReply) -> String {
    let prompt = build_prompt(message);
    format!(
        "
		{prompt},
		[This is a reply to a message from {}: {}",
        reply.author, reply.content
    )
}
