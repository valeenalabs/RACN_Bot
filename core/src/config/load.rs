use crate::openrouter_sdk::request::Parameters;
use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::Read;
use derive_new::new;

const LLM_CONFIG_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/config/llm_parameters.toml");
#[derive(new, Deserialize)]
pub struct Config {
    pub llm_config: LLMConfig,
}

#[derive(Serialize, Deserialize)]
pub struct LLMConfig {
	pub raccooneggs: Parameters,
	pub gooseeggs: Parameters
}

pub fn load_config() -> Result<Config> {
	let llm_config = load_llm_config()?;
	Ok(Config::new(llm_config))
}

fn load_llm_config() -> Result<LLMConfig> {
    let mut file = File::open(format!(
        "{}/{}",
        dotenvy::var("CARGO_MANIFEST_DIR")?,
        LLM_CONFIG_PATH
    ))?;
    let mut contents = String::new();
	file.read_to_string(&mut contents)?;
    let config: LLMConfig = toml::from_str(contents.as_str())?;
	Ok(config)
}
