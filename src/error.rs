//! Centralized error handling for the FMBY Discord bot.
//! 
//! This module provides comprehensive error types that can be used throughout
//! the application for consistent error handling and user-friendly error messages.

use thiserror::Error;
use twilight_http::Error as TwilightHttpError;
use twilight_http::response::DeserializeBodyError;
use twilight_gateway::error::StartRecommendedError;
use sqlx::Error as SqlxError;
use reqwest::Error as ReqwestError;

/// Main application error type that encompasses all possible errors.
/// 
/// This provides a single error type that can be used throughout the application
/// for consistent error handling and logging.
#[derive(Error, Debug)]
pub enum FmbyError {
    /// Database-related errors (connection, query, transaction failures)
    #[error("Database error: {0}")]
    Database(#[from] SqlxError),

    /// Discord API errors (rate limiting, permissions, network issues)
    #[error("Discord API error: {0}")]
    DiscordApi(#[from] TwilightHttpError),

    /// HTTP client errors for external API calls
    #[error("HTTP request failed: {0}")]
    HttpRequest(#[from] ReqwestError),

    /// URL processing and validation errors
    #[error("URL error: {message}")]
    Url { message: String },

    /// Configuration errors (missing config, invalid format)
    #[error("Configuration error: {message}")]
    Config { message: String },

    /// Command execution errors
    #[error("Command error: {message}")]
    Command { message: String },

    /// User input validation errors
    #[error("Invalid input: {message}")]
    Validation { message: String },

    /// Bot permission or authorization errors
    #[error("Permission denied: {message}")]
    Permission { message: String },

    /// External service errors (FMHY API, other services)
    #[error("External service error: {service} - {message}")]
    ExternalService { service: String, message: String },

    /// Generic application errors
    #[error("Application error: {message}")]
    Application { message: String },
}

/// Specialized error type for URL operations
#[derive(Error, Debug)]
pub enum UrlError {
    #[error("Invalid URL format: {url}")]
    InvalidFormat { url: String },

    #[error("URL not found: {url}")]
    NotFound { url: String },

    #[error("URL already exists: {url}")]
    AlreadyExists { url: String },

    #[error("URL extraction failed: {reason}")]
    ExtractionFailed { reason: String },
}

/// Specialized error type for command operations
#[derive(Error, Debug)]
pub enum CommandError {
    #[error("Command not found: {command}")]
    NotFound { command: String },

    #[error("Missing required parameter: {parameter}")]
    MissingParameter { parameter: String },

    #[error("Invalid parameter value: {parameter} = {value}")]
    InvalidParameter { parameter: String, value: String },

    #[error("Insufficient permissions for command: {command}")]
    InsufficientPermissions { command: String },

    #[error("Command execution failed: {reason}")]
    ExecutionFailed { reason: String },
}

/// Result type alias for the main application
pub type FmbyResult<T> = Result<T, FmbyError>;

/// Result type alias for URL operations
pub type UrlResult<T> = Result<T, UrlError>;

/// Result type alias for command operations  
pub type CommandResult<T> = Result<T, CommandError>;

impl FmbyError {
    /// Creates a URL error
    pub fn url(message: impl Into<String>) -> Self {
        Self::Url { message: message.into() }
    }

    /// Creates a configuration error
    pub fn config(message: impl Into<String>) -> Self {
        Self::Config { message: message.into() }
    }

    /// Creates a command error
    pub fn command(message: impl Into<String>) -> Self {
        Self::Command { message: message.into() }
    }

    /// Creates a validation error
    pub fn validation(message: impl Into<String>) -> Self {
        Self::Validation { message: message.into() }
    }

    /// Creates a permission error
    pub fn permission(message: impl Into<String>) -> Self {
        Self::Permission { message: message.into() }
    }

    /// Creates an external service error
    pub fn external_service(service: impl Into<String>, message: impl Into<String>) -> Self {
        Self::ExternalService { 
            service: service.into(), 
            message: message.into() 
        }
    }

    /// Creates an application error
    pub fn application(message: impl Into<String>) -> Self {
        Self::Application { message: message.into() }
    }

    /// Returns true if this is a recoverable error (should not crash the bot)
    pub fn is_recoverable(&self) -> bool {
        match self {
            // These errors should not crash the bot
            FmbyError::Url { .. } 
            | FmbyError::Command { .. }
            | FmbyError::Validation { .. }
            | FmbyError::Permission { .. }
            | FmbyError::HttpRequest(_)
            | FmbyError::ExternalService { .. } => true,

            // These might be more serious
            FmbyError::Database(_) 
            | FmbyError::DiscordApi(_) 
            | FmbyError::Config { .. }
            | FmbyError::Application { .. } => false,
        }
    }

    /// Returns a user-friendly error message (safe to show to Discord users)
    pub fn user_message(&self) -> String {
        match self {
            FmbyError::Url { .. } => "There was an issue processing the URL.".to_string(),
            FmbyError::Command { .. } => "Command could not be executed.".to_string(),
            FmbyError::Validation { message } => format!("Invalid input: {}", message),
            FmbyError::Permission { .. } => "You don't have permission to use this command.".to_string(),
            FmbyError::HttpRequest(_) => "External service is temporarily unavailable.".to_string(),
            FmbyError::ExternalService { service, .. } => {
                format!("{} service is temporarily unavailable.", service)
            }
            // Don't expose internal errors to users
            _ => "An internal error occurred. Please try again later.".to_string(),
        }
    }
}

// Automatic conversions from specialized errors to main error
impl From<UrlError> for FmbyError {
    fn from(err: UrlError) -> Self {
        FmbyError::Url { message: err.to_string() }
    }
}

impl From<CommandError> for FmbyError {
    fn from(err: CommandError) -> Self {
        FmbyError::Command { message: err.to_string() }
    }
}

// Additional conversions for Discord API specific errors
impl From<DeserializeBodyError> for FmbyError {
    fn from(err: DeserializeBodyError) -> Self {
        FmbyError::Application { 
            message: format!("Failed to deserialize Discord API response: {}", err)
        }
    }
}

impl From<StartRecommendedError> for FmbyError {
    fn from(err: StartRecommendedError) -> Self {
        FmbyError::Application { 
            message: format!("Failed to start Discord gateway: {}", err) 
        }
    }
}