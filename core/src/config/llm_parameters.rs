use crate::llm::tool::openrouter::datetime_tool;
use crate::llm::tool::search::search_tool;
use openrouter_sdk::parameter::ModelParameters;

const MODEL: &str = "google/gemini-3-flash-preview";

pub fn raccooneggs_parameters() -> ModelParameters {
    ModelParameters::builder()
        .model(MODEL)
        .temperature(1.0)
        .top_p(1.0)
        .frequency_penalty(0.0)
        .presence_penalty(0.1)
        .top_k(50)
        .repetition_penalty(1.1)
        .tools(vec![datetime_tool()])
        .build()
}

pub fn gooseeggs_parameters() -> ModelParameters {
    ModelParameters::builder()
        .model(MODEL)
        .top_k(50)
        .top_p(1.0)
        .temperature(1.0)
        .presence_penalty(0.1)
        .frequency_penalty(0.0)
        .repetition_penalty(1.1)
        .tools(vec![datetime_tool()])
        .build()
}

pub fn raveneggs_parameters() -> ModelParameters {
    ModelParameters::builder()
        .model(MODEL)
        .tools(vec![search_tool(), datetime_tool()])
        .build()
}
