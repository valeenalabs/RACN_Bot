use anyhow::Result;
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use std::collections::HashMap;
use std::sync::Arc;
use twilight_model::gateway::presence::{ActivityType, Status};

/// Global bot configuration (affects entire bot behavior)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GlobalConfig {
    pub bot_display_name: String,
    pub enabled_commands: Vec<String>,
    pub disabled_commands: Vec<String>,
    pub rich_presence: RichPresenceConfig,
}

/// Rich presence configuration for the bot
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RichPresenceConfig {
    pub enabled: bool,
    pub activity_type: ActivityType,
    pub activity_name: String,
    pub status: Status,
    pub url: Option<String>, // For streaming status
}

/// User-specific configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserConfig {
    pub user_id: u64,
    pub response_preferences: ResponsePreferences,
}

/// Response preferences for URL submission handling
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResponsePreferences {
    pub response_type: ResponseType,
    pub show_embed_previews: bool,
    pub ephemeral_responses: bool,
    pub detailed_feedback: bool,
    pub reaction_acknowledgment: bool,
}

/// Types of response formats for URL submissions
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ResponseType {
    /// Simple text responses
    Text,
    /// Rich embeds with previews
    Embed,
    /// Just reactions, no text
    ReactionOnly,
    /// Direct message responses
    DirectMessage,
}

/// Development/admin configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DevConfig {
    pub debug_mode: bool,
    pub log_level: String,
    pub admin_users: Vec<u64>,
    pub dev_channels: Vec<u64>,
    pub maintenance_mode: bool,
    pub feature_flags: HashMap<String, bool>,
}

/// Configuration manager for all config types
#[derive(Clone)]
pub struct ConfigManager {
    db_pool: Arc<PgPool>,
}

impl ConfigManager {
    pub fn new(db_pool: Arc<PgPool>) -> Self {
        Self { db_pool }
    }

    /// Initialize config tables if they don't exist
    pub async fn initialize_tables(&self) -> Result<()> {
        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS global_config (
                id SERIAL PRIMARY KEY,
                config_key VARCHAR(255) UNIQUE NOT NULL,
                config_value JSONB NOT NULL,
                updated_at TIMESTAMP WITH TIME ZONE DEFAULT NOW()
            )
            "#,
        )
        .execute(&*self.db_pool)
        .await?;

        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS user_config (
                user_id BIGINT PRIMARY KEY,
                config JSONB NOT NULL,
                updated_at TIMESTAMP WITH TIME ZONE DEFAULT NOW()
            )
            "#,
        )
        .execute(&*self.db_pool)
        .await?;

        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS dev_config (
                id SERIAL PRIMARY KEY,
                config_key VARCHAR(255) UNIQUE NOT NULL,
                config_value JSONB NOT NULL,
                updated_at TIMESTAMP WITH TIME ZONE DEFAULT NOW()
            )
            "#,
        )
        .execute(&*self.db_pool)
        .await?;

        // Insert default configurations if they don't exist
        self.create_default_configs().await?;

        Ok(())
    }

    /// Create default configurations
    async fn create_default_configs(&self) -> Result<()> {
        // Default global config
        let default_global = GlobalConfig {
            bot_display_name: "FMBY".to_string(),
            enabled_commands: vec![
                "config".to_string(),
                "dev".to_string(),
                "fun".to_string(),
                "util".to_string(),
            ],
            disabled_commands: vec![],
            rich_presence: RichPresenceConfig {
                enabled: true,
                activity_type: ActivityType::Watching,
                activity_name: "for new URLs".to_string(),
                status: Status::Online,
                url: None,
            },
        };

        let default_dev = DevConfig {
            debug_mode: false,
            log_level: "info".to_string(),
            admin_users: vec![231475499644223489], // The admin ID from restart command
            dev_channels: vec![],
            maintenance_mode: false,
            feature_flags: HashMap::new(),
        };

        // Insert defaults if not exists
        self.set_global_config("main", &default_global).await?;
        self.set_dev_config("main", &default_dev).await?;

        Ok(())
    }

    /// Global config operations
    pub async fn get_global_config(&self, key: &str) -> Result<Option<GlobalConfig>> {
        let row = sqlx::query_as::<_, (serde_json::Value,)>(
            "SELECT config_value FROM global_config WHERE config_key = $1"
        )
        .bind(key)
        .fetch_optional(&*self.db_pool)
        .await?;

        if let Some((value,)) = row {
            Ok(Some(serde_json::from_value(value)?))
        } else {
            Ok(None)
        }
    }

    pub async fn set_global_config(&self, key: &str, config: &GlobalConfig) -> Result<()> {
        let config_json = serde_json::to_value(config)?;
        
        sqlx::query(
            r#"
            INSERT INTO global_config (config_key, config_value)
            VALUES ($1, $2)
            ON CONFLICT (config_key) 
            DO UPDATE SET config_value = $2, updated_at = NOW()
            "#,
        )
        .bind(key)
        .bind(config_json)
        .execute(&*self.db_pool)
        .await?;

        Ok(())
    }

    /// User config operations
    pub async fn get_user_config(&self, user_id: u64) -> Result<Option<UserConfig>> {
        let row = sqlx::query_as::<_, (serde_json::Value,)>(
            "SELECT config FROM user_config WHERE user_id = $1"
        )
        .bind(user_id as i64)
        .fetch_optional(&*self.db_pool)
        .await?;

        if let Some((value,)) = row {
            Ok(Some(serde_json::from_value(value)?))
        } else {
            Ok(None)
        }
    }

    pub async fn set_user_config(&self, user_config: &UserConfig) -> Result<()> {
        let config_json = serde_json::to_value(user_config)?;
        
        sqlx::query(
            r#"
            INSERT INTO user_config (user_id, config)
            VALUES ($1, $2)
            ON CONFLICT (user_id) 
            DO UPDATE SET config = $2, updated_at = NOW()
            "#,
        )
        .bind(user_config.user_id as i64)
        .bind(config_json)
        .execute(&*self.db_pool)
        .await?;

        Ok(())
    }

    pub async fn get_user_config_or_default(&self, user_id: u64) -> Result<UserConfig> {
        if let Some(config) = self.get_user_config(user_id).await? {
            Ok(config)
        } else {
            // Return default user config
            Ok(UserConfig {
                user_id,
                response_preferences: ResponsePreferences {
                    response_type: ResponseType::Embed,
                    show_embed_previews: true,
                    ephemeral_responses: false,
                    detailed_feedback: true,
                    reaction_acknowledgment: true,
                },
            })
        }
    }

    /// Dev config operations
    pub async fn get_dev_config(&self, key: &str) -> Result<Option<DevConfig>> {
        let row = sqlx::query_as::<_, (serde_json::Value,)>(
            "SELECT config_value FROM dev_config WHERE config_key = $1"
        )
        .bind(key)
        .fetch_optional(&*self.db_pool)
        .await?;

        if let Some((value,)) = row {
            Ok(Some(serde_json::from_value(value)?))
        } else {
            Ok(None)
        }
    }

    pub async fn set_dev_config(&self, key: &str, config: &DevConfig) -> Result<()> {
        let config_json = serde_json::to_value(config)?;
        
        sqlx::query(
            r#"
            INSERT INTO dev_config (config_key, config_value)
            VALUES ($1, $2)
            ON CONFLICT (config_key) 
            DO UPDATE SET config_value = $2, updated_at = NOW()
            "#,
        )
        .bind(key)
        .bind(config_json)
        .execute(&*self.db_pool)
        .await?;

        Ok(())
    }

    /// Check if a command is enabled globally
    pub async fn is_command_enabled(&self, command: &str) -> Result<bool> {
        if let Some(config) = self.get_global_config("main").await? {
            Ok(!config.disabled_commands.contains(&command.to_string()) &&
               (config.enabled_commands.is_empty() || config.enabled_commands.contains(&command.to_string())))
        } else {
            Ok(true) // Default to enabled if no config found
        }
    }

    /// Check if user has admin privileges
    pub async fn is_admin_user(&self, user_id: u64) -> Result<bool> {
        if let Some(config) = self.get_dev_config("main").await? {
            Ok(config.admin_users.contains(&user_id))
        } else {
            Ok(false)
        }
    }

    /// Get current rich presence config
    pub async fn get_rich_presence_config(&self) -> Result<Option<RichPresenceConfig>> {
        if let Some(config) = self.get_global_config("main").await? {
            Ok(Some(config.rich_presence))
        } else {
            Ok(None)
        }
    }
}

impl Default for ResponsePreferences {
    fn default() -> Self {
        Self {
            response_type: ResponseType::Embed,
            show_embed_previews: true,
            ephemeral_responses: false,
            detailed_feedback: true,
            reaction_acknowledgment: true,
        }
    }
}

impl Default for RichPresenceConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            activity_type: ActivityType::Watching,
            activity_name: "for new URLs".to_string(),
            status: Status::Online,
            url: None,
        }
    }
}