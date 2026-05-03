use crate::openrouter_sdk::request::Parameters;
use crate::BotIdentity;
use anyhow::Result;
use derive_new::new;
use serde::Deserialize;
use std::fmt::Write;
use std::fs::File;
use std::io::Read;

const LLM_CONFIG_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/config/llm/");

#[derive(Deserialize, new)]
pub struct BotConfig {
    pub prompt: String,
    pub parameters: Parameters,
}
#[derive(new, Deserialize)]
pub struct Config {
    pub raccooneggs: BotConfig,
    pub gooseeggs: BotConfig,
	pub raveneggs: BotConfig
}

pub fn load_config() -> Result<Config> {
    let raccooneggs: BotConfig = BotConfig {
        prompt: load_llm_prompt(BotIdentity::Raccooneggs)?,
        parameters: load_parameters(BotIdentity::Raccooneggs)?,
    };
	let gooseeggs = BotConfig {
		prompt: load_llm_prompt(BotIdentity::Gooseeggs)?,
		parameters: load_parameters(BotIdentity::Gooseeggs)?
	};
	let raveneggs = BotConfig {
		prompt: load_llm_prompt(BotIdentity::Raveneggs)?,
		parameters: load_parameters(BotIdentity::Raveneggs)?
	};
	let config = Config::new(raccooneggs, gooseeggs, raveneggs);
    Ok(config)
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
