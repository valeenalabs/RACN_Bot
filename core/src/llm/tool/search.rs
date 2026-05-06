use crate::openrouter_sdk::tools::{
    FunctionTool,
    ParameterProperties,
    PropertyType,
    Tool,
    ToolParameters,
};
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
    Tool::Function(function())
}

fn function() -> FunctionTool {
    FunctionTool::new(
        String::from(TOOL_NAME),
        String::from(TOOL_DESC),
        parameters(),
    )
}

fn parameters() -> ToolParameters {
    ToolParameters::new(
        String::from("object"),
        properties(),
        vec![String::from("query")],
    )
}

fn properties() -> HashMap<String, ParameterProperties> {
    let query_property =
        ParameterProperties::new(PropertyType::String, String::from(QUERY_DESC), None);
    let country_property =
        ParameterProperties::new(PropertyType::String, String::from(COUNTRY_DESC), None);
    let search_lang_property =
        ParameterProperties::new(PropertyType::String, String::from(SEARCH_LANG_DESC), None);
    HashMap::from([
        (String::from("query"), query_property),
        (String::from("country"), country_property),
        (String::from("search_lang"), search_lang_property),
    ])
}
