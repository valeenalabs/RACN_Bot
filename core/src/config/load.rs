use crate::BotIdentity;
use crate::config::llm_parameters;
use crate::openrouter_sdk::parameters::Parameters;
use anyhow::Result;
use derive_builder::Builder;
use serde::Deserialize;
use std::fmt::Write;
use std::fs::File;
use std::io::Read;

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
                .parameters(llm_parameters::raccooneggs_parameters()?)
                .identity(bot_identity);
        }
        BotIdentity::Gooseeggs => {
            config
                .prompt(load_llm_prompt(bot_identity)?)
                .parameters(llm_parameters::gooseeggs_parameters()?)
                .identity(bot_identity);
        }
        BotIdentity::Raveneggs => {
            config
                .prompt(load_llm_prompt(bot_identity)?)
                .parameters(llm_parameters::raveneggs_parameters()?)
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
