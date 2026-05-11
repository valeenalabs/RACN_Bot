use openrouter_sdk::tool::{
    FunctionDefinition,
    FunctionParameters,
    FunctionToolWrapper,
    OpenRouterTool,
    ParameterProperty,
    PropertyType,
    Tool,
};
use std::collections::HashMap;

pub fn search_tool() -> Tool {
    const TOOL_NAME: &str = "brave_search";
    const TOOL_DESC: &str = "Brave LLM Context Search.";
    const SEARCH_LANG_DESC: &str = "The 2 or more character language code for which the search results \
		are provided. Available options:";
    const COUNTRY_DESC: &str = "The 2 character country code where the search results come from. Must\
 be in uppercase. Available options:";
    const QUERY_DESC: &str = "The search query term. Maximum of 400 characters and 50 words in the \
query.";
    const QUERIES_DESC: &str = "The search queries terms. Maximum of 400 characters and 50 words \
	per query. Maximum 2 queries.";
    Tool::Function(
        FunctionToolWrapper::builder()
            .function(
                FunctionDefinition::builder()
                    .name(TOOL_NAME)
                    .description(TOOL_DESC)
                    .parameters(
                        FunctionParameters::builder()
                            .properties(HashMap::from([
                                (
                                    "query".into(),
                                    ParameterProperty::builder()
                                        .property_type(PropertyType::String)
                                        .description(QUERY_DESC)
                                        .build(),
                                ),
                                (
                                    "queries".into(),
                                    ParameterProperty::builder()
                                        .property_type(PropertyType::Array)
                                        .description(QUERIES_DESC)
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
                            ]))
                            .build(),
                    )
                    .build(),
            )
            .build(),
    )
}

pub fn datetime_tool() -> Tool {
    Tool::OpenRouter(
        OpenRouterTool::builder()
            .tool_type("openrouter:datetime")
            .parameters(HashMap::from([("timezone".to_string(), "UTC".to_string())]))
            .build(),
    )
}
