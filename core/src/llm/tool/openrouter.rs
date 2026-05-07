use openrouter_sdk::tool::{OpenRouterTool, Tool};
use std::collections::HashMap;

pub fn datetime_tool() -> Tool {
    Tool::OpenRouter(
        OpenRouterTool::builder()
            .tool_type("openrouter:datetime")
            .parameters(HashMap::from([("timezone".to_string(), "UTC".to_string())]))
            .build(),
    )
}
