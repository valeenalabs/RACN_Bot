use anyhow::Result;
use serde::Deserialize;
use std::collections::HashMap;
use std::fs;
use once_cell::sync::Lazy;
use rand::seq::SliceRandom;

#[derive(Deserialize, Debug)]
pub struct DramaConfig {
    pub people: Vec<String>,
    pub servers: Vec<String>,
    pub bsoftware: Vec<String>,
    pub phrases: Vec<String>,
    pub replacers: HashMap<String, String>,
}

static DRAMA_CONFIG: Lazy<Result<DramaConfig, anyhow::Error>> = Lazy::new(|| {
    let content = fs::read_to_string("config/drama.toml")?;
    let config: DramaConfig = toml::from_str(&content)?;
    Ok(config)
});

impl DramaConfig {
    pub fn load() -> Result<&'static DramaConfig> {
        match &*DRAMA_CONFIG {
            Ok(config) => Ok(config),
            Err(e) => Err(anyhow::anyhow!("Failed to load drama config: {}", e)),
        }
    }

    pub fn generate_drama(&self) -> Result<String> {
        let mut rng = rand::thread_rng();
        
        // Pick a random phrase
        let phrase = self.phrases
            .choose(&mut rng)
            .ok_or_else(|| anyhow::anyhow!("No drama phrases available"))?;

        // Replace placeholders with random selections
        let mut result = phrase.clone();
        
        // Replace each placeholder type
        for (placeholder, array_name) in &self.replacers {
            let array = match array_name.as_str() {
                "people" => &self.people,
                "servers" => &self.servers,
                "bsoftware" => &self.bsoftware,
                _ => continue,
            };

            // Replace all occurrences of this placeholder with random selections
            while result.contains(placeholder) {
                if let Some(replacement) = array.choose(&mut rng) {
                    result = result.replacen(placeholder, replacement, 1);
                } else {
                    break;
                }
            }
        }

        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_drama_generation() {
        let config = DramaConfig {
            people: vec!["Alice".to_string(), "Bob".to_string()],
            servers: vec!["TestServer".to_string()],
            bsoftware: vec!["BadApp".to_string()],
            phrases: vec!["%p gets banned from %s for using %b.".to_string()],
            replacers: [
                ("%p".to_string(), "people".to_string()),
                ("%s".to_string(), "servers".to_string()),
                ("%b".to_string(), "bsoftware".to_string()),
            ].into_iter().collect(),
        };

        let drama = config.generate_drama().unwrap();
        assert!(drama.contains("Alice") || drama.contains("Bob"));
        assert!(drama.contains("TestServer"));
        assert!(drama.contains("BadApp"));
        assert!(!drama.contains("%p"));
        assert!(!drama.contains("%s"));
        assert!(!drama.contains("%b"));
    }
}