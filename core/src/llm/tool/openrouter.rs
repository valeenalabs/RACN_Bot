use crate::openrouter_sdk::tools::{OpenRouterTool, Tool};
use std::collections::HashMap;

pub fn datetime_tool() -> Tool {
    Tool::OpenRouter(OpenRouterTool::new(
        String::from("openrouter:datetime"),
        HashMap::from([(String::from("timezone"), String::from("UTC"))]),
    ))
}
