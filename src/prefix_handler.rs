use std::collections::HashMap;
use std::sync::Arc;
use twilight_model::{
    application::{
        command::CommandType,
        interaction::{
            application_command::CommandData,
            Interaction,
            InteractionType
        }
    },
    gateway::payload::incoming::MessageCreate,
    id::Id,
};
use twilight_interactions::command::CommandModel;
use crate::{
    commands::FmbyCommand,
    context::{Context, PREFIX},
};

/// Handles prefix commands by creating fake interactions
pub async fn handle_prefix_command(
    ctx: Arc<Context>, 
    message: &MessageCreate
) -> anyhow::Result<()> {
    let content = &message.content;
    
    // Remove the prefix
    if !content.starts_with(PREFIX) {
        return Ok(());
    }
    
    let command_part = &content[PREFIX.len_utf8()..].trim();
    
    // Parse the command and arguments
    let parts: Vec<&str> = command_part.split_whitespace().collect();
    if parts.is_empty() {
        return Ok(());
    }
    
    // Try to match the command to our slash commands
    let fake_command_data = match parse_prefix_to_command_data(parts) {
        Some(data) => data,
        None => {
            tracing::debug!("Unknown prefix command: {}", parts[0]);
            return Ok(());
        }
    };
    
    // Parse the command using the existing command handler
    let command = FmbyCommand::from_interaction(fake_command_data.clone().into())?;

    // Create a minimal interaction for the command to work with
    let interaction = Interaction {
        application_id: ctx.application_id,
        id: Id::new(1), // Fake ID
        kind: InteractionType::ApplicationCommand,
        data: Some(twilight_model::application::interaction::InteractionData::ApplicationCommand(
            Box::new(fake_command_data)
        )),
        guild_id: message.guild_id,
        channel_id: Some(message.channel_id),
        channel: None,
        member: None,
        message: None,
        token: "fake_token".to_string(), // This won't be used for responses
        user: Some(message.author.clone()),
        locale: None,
        guild_locale: None,
        app_permissions: None,
        authorizing_integration_owners: Default::default(),
        context: None,
        entitlements: vec![],
        guild: None,
    };
    
    tracing::info!("Executing prefix command '{}' from user {}", parts[0], message.author.name);
    
    // Run the command (note: this will need special handling for responses)
    command.run(interaction, &ctx.http, ctx).await?;
    
    Ok(())
}

/// Parse prefix command into CommandData
fn parse_prefix_to_command_data(parts: Vec<&str>) -> Option<CommandData> {
    if parts.is_empty() {
        return None;
    }
    
    // Map prefix commands to slash command equivalents
    let command_data = match parts[0] {
        "ping" => CommandData {
            id: Id::new(1),
            kind: CommandType::ChatInput,
            name: "fmby".to_string(),
            guild_id: None,
            options: vec![
                twilight_model::application::interaction::application_command::CommandDataOption {
                    name: "ping".to_string(),
                    value: twilight_model::application::interaction::application_command::CommandOptionValue::SubCommand(vec![]),
                }
            ],
            resolved: None,
            target_id: None,
        },

        "restart" => CommandData {
            id: Id::new(2),
            kind: CommandType::ChatInput,
            name: "fmby".to_string(),
            guild_id: None,
            options: vec![
                twilight_model::application::interaction::application_command::CommandDataOption {
                    name: "restart".to_string(),
                    value: twilight_model::application::interaction::application_command::CommandOptionValue::SubCommand(vec![]),
                }
            ],
            resolved: None,
            target_id: None,
        },
        
        "config" => {
            if parts.len() < 2 {
                return None;
            }
            
            let subcommand = match parts[1] {
                "show" => "configshow",
                "set-name" | "setname" => "configsetname",
                "rss-enable" | "rssenable" => "configrssenable", 
                "rss-disable" | "rssdisable" => "configrssdisable",
                _ => return None,
            };
            
            let mut options = vec![];
            
            // Handle arguments for specific subcommands
            if subcommand == "configsetname" && parts.len() >= 3 {
                options.push(twilight_model::application::interaction::application_command::CommandDataOption {
                    name: "name".to_string(),
                    value: twilight_model::application::interaction::application_command::CommandOptionValue::String(parts[2..].join(" ")),
                });
            }
            
            CommandData {
                id: Id::new(3),
                kind: CommandType::ChatInput,
                name: "fmby".to_string(),
                guild_id: None,
                options: vec![
                    twilight_model::application::interaction::application_command::CommandDataOption {
                        name: subcommand.to_string(),
                        value: twilight_model::application::interaction::application_command::CommandOptionValue::SubCommand(options),
                    }
                ],
                resolved: None,
                target_id: None,
            }
        },
        
        _ => return None,
    };
    
    Some(command_data)
}