use openrouter_sdk::tool::{FunctionTool, ParameterProperty, PropertyType, Tool};
use std::collections::HashMap;

const TOOL_NAME: &str = "brave_search";
const TOOL_DESC: &str = "Brave LLM Context Search. One query per tool call. You will receive 5 \
results. Call this tool \
multiple times \
    if you need to research different aspects of a question.";
const SEARCH_LANG_DESC: &str = "The 2 or more character language code for which the search results \
		are provided. Available options:";
const COUNTRY_DESC: &str = "The 2 character country code where the search results come from. Must\
 be in uppercase. Available options:";
const QUERY_DESC: &str = "The search query term. Maximum of 400 characters and 50 words in the \
query.";

pub fn search_tool() -> Tool {
    Tool::Function(FunctionTool {
        name: TOOL_NAME.into(),
        description: TOOL_DESC.into(),
        required: vec!["query".into()],
        properties: HashMap::from([
            (
                "query".into(),
                ParameterProperty::builder()
                    .property_type(PropertyType::String)
                    .description(QUERY_DESC)
                    .build(),
            ),
            (
                "country".into(),
                ParameterProperty::builder()
                    .property_type(PropertyType::String)
                    .description(COUNTRY_DESC)
                    .build(),
            ),
            (
                "search_lang".into(),
                ParameterProperty::builder()
                    .property_type(PropertyType::String)
                    .description(SEARCH_LANG_DESC)
                    .build(),
            ),
        ]),
    })
}
