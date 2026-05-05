use crate::openrouter_sdk::parameters::{Parameters, ParametersBuilder};
use anyhow::Result;
use crate::openrouter_sdk::tools::{get_datetime_tool, get_search_tool};

const MODEL: &str = "google/gemini-3-flash-preview";

pub fn raccooneggs_parameters() -> Result<Parameters> {
	Ok(ParametersBuilder::default()
		.model(MODEL)
		.temperature(1.0)
		.top_p(1.0)
		.frequency_penalty(0)
		.presence_penalty(0.1)
		.top_k(50)
		.repetition_penalty(1.1)
		.tools(vec![get_datetime_tool()?])
		.build()?)
}

pub fn gooseeggs_parameters() -> Result<Parameters> {
	Ok(ParametersBuilder::default()
		.model(MODEL)
		.top_k(50)
		.top_p(1.0)
		.temperature(1.0)
		.presence_penalty(0.1)
		.frequency_penalty(0)
		.repetition_penalty(1.1)
		.tools(vec![get_datetime_tool()?])
		.build()?)
}

pub fn raveneggs_parameters() -> Result<Parameters> {
	Ok(ParametersBuilder::default()
		.model(MODEL)
		.tools(vec![get_search_tool()?, get_datetime_tool()?])
		.build()?)
}