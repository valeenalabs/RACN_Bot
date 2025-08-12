/// Utilities for Discord bot operations.
///
/// This module provides helper functions for common Discord API operations
/// like message deletion, user avatar retrieval, and URL processing.
use std::sync::Arc;
use twilight_model::id::{Id as TwilightID};
use twilight_model::id::marker::{ChannelMarker, MessageMarker, UserMarker};
use twilight_util::builder::embed::ImageSource;
use crate::context::Context;

/// Deletes a Discord message with proper error handling.
/// 
/// This function attempts to delete a message and logs any errors that occur.
/// It will not panic if the deletion fails (e.g., due to permissions or if the message was already deleted).
/// 
/// # Arguments
/// * `ctx` - The bot context containing the HTTP client
/// * `channel_id` - The ID of the channel containing the message
/// * `message_id` - The ID of the message to delete
/// 
/// # Example
/// ```rust,no_run
/// delete_message(ctx, channel_id, message_id).await;
/// ```
pub async fn delete_message(
	ctx: Arc<Context>,
	channel_id: impl Into<TwilightID<ChannelMarker>>,
	message_id: impl Into<TwilightID<MessageMarker>>
) {
	let channel_id = channel_id.into();
	let message_id = message_id.into();

	if let Err(e) = ctx.http.delete_message(channel_id, message_id).await {
		tracing::error!("Error while deleting message {message_id} in {channel_id}!\n{e}")
	}
}

pub async fn add_message_reaction(message_id: u64, channel_id: u64) {

}


/// Retrieves a user's avatar image source with graceful fallback handling.
/// 
/// This function fetches a user's custom avatar from Discord. If the user has no custom avatar
/// or if the API request fails, it falls back to Discord's default avatar system.
/// This ensures the bot never crashes due to avatar-related API failures.
/// 
/// # Arguments
/// * `ctx` - The bot context containing the HTTP client
/// * `user_id` - The Discord user ID to fetch the avatar for
/// 
/// # Returns
/// An `ImageSource` that can be used in Discord embeds. Never fails - always returns a valid image source.
/// 
/// # Fallback Behavior
/// 1. If the user has a custom avatar, uses that
/// 2. If no custom avatar or API fails, uses Discord's default avatar based on user ID
/// 3. If even the default avatar URL fails, uses a simple attachment reference
/// 
/// # Example
/// ```rust,no_run
/// let avatar = get_avatar_url(ctx, user_id).await;
/// // avatar can now be safely used in an embed without error checking
/// ```
pub async fn get_avatar_url(ctx: Arc<Context>, user_id: impl Into<TwilightID<UserMarker>>) ->
                                                                                      ImageSource {
	let user_id = user_id.into();
	
	// Helper function to create fallback avatar
	let create_fallback_avatar = || {
		let default_avatar = format!("https://cdn.discordapp.com/embed/avatars/{}.png", user_id.get() % 5);
		ImageSource::url(default_avatar).unwrap_or_else(|_| {
			// If even the default URL fails, create a simple attachment reference
			ImageSource::attachment("default.png").unwrap_or_else(|_| {
				// Last resort: use a very simple attachment name that should always work
				ImageSource::attachment("avatar.png").expect("Failed to create fallback ImageSource")
			})
		})
	};
	
	// Handle potential API failures gracefully
	let user = match ctx.http.user(user_id).await {
		Ok(response) => match response.model().await {
			Ok(user) => user,
			Err(e) => {
				tracing::warn!("Failed to get user model for {}: {}", user_id, e);
				return create_fallback_avatar();
			}
		},
		Err(e) => {
			tracing::warn!("Failed to fetch user {}: {}", user_id, e);
			return create_fallback_avatar();
		}
	};
	
	// Handle case where user has no custom avatar
	match user.avatar {
		Some(image_hash) => {
			let image_url = format!("https://cdn.discordapp.com/avatars/{}/{image_hash}.png", user_id.get());
			ImageSource::url(image_url).unwrap_or_else(|e| {
				tracing::warn!("Failed to create ImageSource from avatar URL: {}", e);
				create_fallback_avatar()
			})
		},
		None => {
			// User has no custom avatar, use Discord's default
			create_fallback_avatar()
		}
	}
}

/// Retrieves a user's display name with graceful fallback handling.
/// 
/// This function fetches a user's preferred display name (global name) from Discord.
/// If the display name is unavailable or the API request fails, it falls back to 
/// the user's username, or ultimately to a generic user identifier.
/// 
/// # Arguments
/// * `ctx` - The bot context containing the HTTP client
/// * `user_id` - The Discord user ID to fetch the display name for
/// 
/// # Returns
/// A `String` containing the user's display name. Never fails - always returns a valid name.
/// 
/// # Fallback Behavior
/// 1. Uses the user's global display name if available
/// 2. Falls back to the user's username if no display name
/// 3. Uses a generic "User#ID" format if API calls fail
/// 
/// # Example
/// ```rust,no_run
/// let display_name = get_display_name(ctx, user_id).await;
/// println!("User: {}", display_name); // Always safe to use
/// ```
pub async fn get_display_name(ctx: Arc<Context>, user_id: impl Into<TwilightID<UserMarker>>) ->
                                                                                             String {
	let user_id = user_id.into();
	
	// Handle API failures gracefully
	let user = match ctx.http.user(user_id).await {
		Ok(response) => match response.model().await {
			Ok(user) => user,
			Err(e) => {
				tracing::warn!("Failed to get user model for {}: {}", user_id, e);
				return format!("User#{}", user_id.get()); // Fallback to generic name
			}
		},
		Err(e) => {
			tracing::warn!("Failed to fetch user {}: {}", user_id, e);
			return format!("User#{}", user_id.get()); // Fallback to generic name
		}
	};
	
	// Prefer global_name (display name), fallback to username
	user.global_name
		.or(Some(user.name))
		.unwrap_or_else(|| format!("User#{}", user_id.get()))
}

/// Cleans and normalizes a URL string for consistent processing.
/// 
/// This function removes common URL prefixes and suffixes to create a canonical
/// form of the URL for comparison and storage. This is useful for detecting
/// duplicate URLs regardless of how users format them.
/// 
/// # Arguments
/// * `url` - The URL string to clean (borrowed reference)
/// 
/// # Returns
/// A string slice with the cleaned URL. The lifetime matches the input string.
/// 
/// # Transformations Applied
/// 1. Trims whitespace from both ends
/// 2. Removes "https://" prefix if present
/// 3. Removes "http://" prefix if present  
/// 4. Removes "www." prefix if present
/// 5. Removes trailing "/" if present
/// 
/// # Example
/// ```rust
/// assert_eq!(clean_url("  https://www.example.com/  "), "example.com");
/// assert_eq!(clean_url("http://example.com/"), "example.com");
/// assert_eq!(clean_url("www.example.com"), "example.com");
/// ```
pub fn clean_url(url: &str) -> &str {
	url.trim()
	   .trim_start_matches("https://")
	   .trim_start_matches("http://")
	   .trim_start_matches("www.")
	   .trim_end_matches('/')
}