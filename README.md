# FMBY Discord Bot

A Discord bot for managing and organizing links in the FMHY (Free Media Heck Yeah) community server.

## Features

- **URL Management**: Automatically processes and categorizes URLs posted in channels
- **RSS Integration**: Monitors RSS feeds and posts updates (configurable)
- **Database Integration**: Uses Supabase PostgreSQL for persistent storage
- **Slash Commands**: Modern Discord slash command interface
- **Docker Support**: Containerized deployment with self-restart capability

## Commands

- `/fmby ping` - Check bot responsiveness and latency
- `/fmby info` - Display bot information  
- `/fmby restart` - Restart the bot container (admin only)
- `/fmby config` - Configuration management
- `/fmby fun` - Fun/entertainment commands

## Quick Start

### Prerequisites
- Docker and Docker Compose
- Discord bot token
- Supabase project with PostgreSQL database

### Setup

1. **Clone and navigate to project:**
   ```bash
   cd fmby-dev
   ```

2. **Configure environment:**
   ```bash
   cp .env.example .env
   # Edit .env with your Discord token and Supabase URL
   ```

3. **Run with Docker:**
   ```bash
   docker compose up -d --build
   ```

4. **Check logs:**
   ```bash
   docker compose logs -f fmby-bot
   ```

## Architecture

```
src/
├── main.rs              # Entry point, Discord gateway setup
├── event_handler.rs     # Message and interaction event processing
├── context.rs           # Shared application state
├── config_manager.rs    # Database configuration management
├── rss_service.rs       # RSS feed monitoring and posting
├── url_submission_handler.rs  # URL processing and validation
├── db_operations.rs     # Database queries and operations
├── message_data.rs      # Message formatting utilities
├── error.rs            # Error types and handling
└── commands/           # Slash command implementations
    ├── mod.rs          # Command routing
    ├── config.rs       # Configuration commands
    ├── dev.rs          # Development/admin commands  
    ├── fun.rs          # Entertainment commands
    └── util.rs         # Utility commands
```

## Database Schema

The bot uses Supabase PostgreSQL with these key tables:

- `global_config` - Bot configuration settings
- `rss_feeds` - RSS feed definitions and status
- `url_submissions` - Processed URLs and metadata
- Channel-specific tables for categorized URLs

## Environment Variables

| Variable | Description | Required |
|----------|-------------|----------|
| `DISCORD_TOKEN` | Discord bot token | Yes |
| `DATABASE_URL` | Supabase PostgreSQL connection string | Yes |
| `FMBY_LOG_LEVEL` | Logging level (debug/info/warn/error) | No (default: info) |
| `FMBY_DEV_MODE` | Enable development mode with debug logging | No (default: false) |
| `RUST_LOG` | Rust-specific logging configuration | No (default: info) |

## Development

### Local Development
```bash
# Install Rust nightly (required for edition 2024 deps)
rustup install nightly
rustup default nightly

# Run locally
cargo run
```

### Testing
```bash
cargo test
```

### Code Structure
- **Event-driven architecture** using Twilight Discord library
- **Async/await** throughout for non-blocking operations  
- **Database pooling** with SQLx for efficient connection management
- **Modular command system** with clear separation of concerns
- **Error handling** with anyhow for ergonomic error propagation

## Docker Details

- **Multi-stage build** for optimized production images
- **Non-root user** for security
- **Minimal runtime** using Debian slim (127MB final image)
- **Self-restart capability** via `/fmby restart` command
- **Persistent data** through Supabase (no local volumes needed)

## RSS Integration

The bot monitors RSS feeds and posts updates to configured channels. RSS functionality can be enabled/disabled via database configuration.

## Contributing

1. Follow existing code patterns and naming conventions
2. Add appropriate error handling with `anyhow::Result`
3. Include tracing logs for debugging
4. Test Docker builds before submitting changes
5. Update this README for significant feature additions

## Troubleshooting

**Bot not responding to commands:**
- Verify Discord token is valid
- Check container logs: `docker compose logs fmby-bot`
- Ensure bot has proper Discord permissions

**Database connection issues:**
- Verify Supabase URL and credentials
- Check network connectivity to Supabase
- Review database logs in Supabase dashboard

**Container won't start:**
- Check Docker daemon is running
- Verify .env file has correct values
- Review build logs for compilation errors