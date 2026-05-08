use crate::BotIdentity;
use crate::config::llm_parameters;
use bon::Builder;
use openrouter_sdk::parameter::ModelParameters;
use std::fmt::Write;
use std::fs::File;
use std::io::Read;

const LLM_CONFIG_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/config/llm/");

#[derive(Builder, Debug)]
pub struct BotConfig {
    pub identity: BotIdentity,
    pub prompt: String,
    pub parameters: ModelParameters,
}

pub fn load_config(bot_identity: BotIdentity) -> BotConfig {
    let config = BotConfig::builder();
    match bot_identity {
        BotIdentity::Raccooneggs => config
            .prompt(load_llm_prompt(bot_identity))
            .parameters(llm_parameters::raccooneggs_parameters())
            .identity(bot_identity)
            .build(),
        BotIdentity::Gooseeggs => config
            .prompt(load_llm_prompt(bot_identity))
            .parameters(llm_parameters::gooseeggs_parameters())
            .identity(bot_identity)
            .build(),
        BotIdentity::Raveneggs => config
            .prompt(load_llm_prompt(bot_identity))
            .parameters(llm_parameters::raveneggs_parameters())
            .identity(bot_identity)
            .build(),
    }
}
fn load_llm_prompt(bot: BotIdentity) -> String {
    let mut prompt_file = File::open(format!(
        "{LLM_CONFIG_PATH}/{}.toml",
        bot.to_string().to_lowercase()
    ))
    .expect("No config file found!}");
    let mut prompt_content = String::new();
    prompt_file
        .read_to_string(&mut prompt_content)
        .expect("Failed to read the prompt content");

    let mut base_file = File::open(format!("{LLM_CONFIG_PATH}/base.toml")).expect(
        "Failed to open\
     the base.toml file",
    );
    let mut base_content = String::new();
    base_file
        .read_to_string(&mut base_content)
        .expect("Failed to read the base.toml content");

    let mut shop_file = File::open(format!("{LLM_CONFIG_PATH}/shop.toml")).expect(
        "Failed to open\
     the shop.toml file",
    );
    let mut shop_content = String::new();
    shop_file
        .read_to_string(&mut shop_content)
        .expect("Failed to read the shop.toml content");
    let mut prompt = String::new();
    write!(
        &mut prompt,
        "{} {} {}",
        prompt_content, base_content, shop_content
    )
    .expect("Failed to write the full prompt together");

    prompt
}
