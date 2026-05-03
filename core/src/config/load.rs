use crate::openrouter_sdk::request::Parameters;
use crate::BotIdentity;
use anyhow::Result;
use derive_new::new;
use serde::Deserialize;
use std::fmt::Write;
use std::fs::File;
use std::io::Read;
use derive_builder::Builder;

const LLM_CONFIG_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/config/llm/");

#[derive(Deserialize, Builder)]
pub struct BotConfig {
	pub identity: BotIdentity,
    pub prompt: String,
    pub parameters: Parameters,
}

pub fn load_config(bot_identity: BotIdentity) -> Result<BotConfig> {
	let mut config = BotConfigBuilder::default();
	match bot_identity {
		BotIdentity::Raccooneggs => {
			config
				.prompt(load_llm_prompt(bot_identity)?)
				.parameters(load_parameters(bot_identity)?)
				.identity(bot_identity);
		}
		BotIdentity::Gooseeggs => {
			config
				.prompt(load_llm_prompt(bot_identity)?)
				.parameters(load_parameters(bot_identity)?)
				.identity(bot_identity);
		}
		BotIdentity::Raveneggs => {
			config
				.prompt(load_llm_prompt(bot_identity)?)
				.parameters(load_parameters(bot_identity)?)
				.identity(bot_identity);
		}
	}
	
	Ok(config.build()?)
}

fn load_llm_prompt(bot: BotIdentity) -> Result<String> {
    let mut prompt_file = File::open(format!(
        "{LLM_CONFIG_PATH}/{}.toml",
        bot.to_string().to_lowercase()
    ))?;
	let mut prompt_content = String::new();
	prompt_file.read_to_string(&mut prompt_content)?;

	let mut base_file = File::open(format!("{LLM_CONFIG_PATH}/base.toml"))?;
	let mut base_content = String::new();
	base_file.read_to_string(&mut base_content)?;

    let mut shop_file = File::open(format!("{LLM_CONFIG_PATH}/shop.toml"))?;
	let mut shop_content = String::new();
	shop_file.read_to_string(&mut shop_content)?;
    let mut prompt = String::new();
	write!(
        &mut prompt,
        "{} {} {}",
        prompt_content, base_content, shop_content
    )?;

    Ok(prompt)
}

fn load_parameters(bot: BotIdentity) -> Result<Parameters> {
    let mut file = File::open(format!("{LLM_CONFIG_PATH}/llm_parameters.toml"))?;
    let mut content = String::new();
    file.read_to_string(&mut content)?;
    let value: toml::Value = toml::from_str(&*content)?;
    let param_value = &value[bot.to_string().to_lowercase()];
    let parameters: Parameters = param_value.clone().try_into()?;
    Ok(parameters)
}
