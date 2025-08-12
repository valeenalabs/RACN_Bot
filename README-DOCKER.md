# FMBY Bot Docker Setup

This directory contains the Docker configuration for running the FMBY Discord bot.

## Prerequisites

- Docker and Docker Compose installed
- Supabase database project set up
- Discord bot token

## Setup

1. **Copy environment file:**
   ```bash
   cp .env.example .env
   ```

2. **Edit the `.env` file with your values:**
   - `DISCORD_TOKEN`: Your Discord bot token
   - `DATABASE_URL`: Your Supabase PostgreSQL connection string

3. **Build and run:**
   ```bash
   docker compose up -d --build
   ```

## Commands

- **Start the bot:** `docker compose up -d`
- **Stop the bot:** `docker compose down`
- **Rebuild and restart:** `docker compose up -d --build`
- **View logs:** `docker compose logs -f fmby-bot`
- **Restart just the bot:** `docker compose restart fmby-bot`

## Bot Restart Command

The bot includes a `/dev restart` command that can restart the Docker container from within Discord. This requires:

1. Admin permissions in Discord
2. Docker socket mounted in the container (`/var/run/docker.sock`)
3. Proper user permissions to execute docker commands

## Environment Variables

| Variable | Description | Default |
|----------|-------------|---------|
| `DISCORD_TOKEN` | Discord bot token | **Required** |
| `DATABASE_URL` | Supabase PostgreSQL connection string | **Required** |
| `FMBY_LOG_LEVEL` | Log level (debug, info, warn, error) | `info` |
| `FMBY_DEV_MODE` | Enable development mode | `false` |
| `RUST_LOG` | Rust logging configuration | `info` |

## Troubleshooting

- **Container fails to start:** Check the logs with `docker compose logs fmby-bot`
- **Database connection issues:** Verify your `DATABASE_URL` is correct
- **Restart command not working:** Ensure Docker socket is properly mounted

## Security Notes

The container runs with Docker socket access to enable the restart functionality. In production, consider:
- Limiting Docker socket access
- Using proper user permissions
- Implementing additional authentication for restart commands