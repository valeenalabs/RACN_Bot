# Settings Planification

Single Guild Per Instance:
- Each bot instance knows its guild ID at startup
- No need for guild_id in database tables
- Config becomes global bot settings, not per-guild

Simplified Config Structure:
Bot Settings (single row):
- commands_enabled: bool
- rss_thread_id: Option<channel_id>
- rss_feeds: Vec<String>

User Settings:
- user_id: primary key
- reply_on_removal: bool
- language: String (later)

Environment Differences:
- Dev instance: GUILD_ID=dev_guild_id
- Prod instance: GUILD_ID=main_guild_id
- Same codebase, different config/database

Benefits:
- Much simpler database schema
- No guild validation needed
- Can test config changes in dev without affecting prod
- Easy to have different RSS feeds or settings per environment

Config Commands:
- /config just modifies the single bot config row
- No guild context needed in commands