use serde_json::{json, Value};

pub fn serialize(model: &str, stream: bool, content: String, user: String) -> Value {
    json!({
        "model": model,
        "stream": stream,
        "messages": [{"role": "user", "content": content}],
        "user": user
    })
}
