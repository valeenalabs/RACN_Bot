# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Developer Context & Preferences

**Experience Level:** This is the developer's first major Rust project. They are learning Rust and async programming patterns while building this Discord bot with Twilight-rs.

**Learning Style:**
- Prefers learning by doing over theoretical explanations
- Benefits from step-by-step implementations with detailed comments
- Needs "why" explanations alongside "how" implementations
- Values practical examples over abstract concepts

**Development Environment:**
- **OS:** Arch Linux
- **IDE:** JetBrains RustRover
- **Target:** Cloud platform deployment

**Code Assistance Approach:**
- **COST-CONSCIOUS DEVELOPMENT:** This is a hobby project - keep solutions simple, direct, and working on first try
- Prefer simple, human-scaled solutions over complex architectures
- Make working code immediately without needing fixes or refactoring
- Always analyze existing code first to understand current patterns and architecture
- Provide complete, working examples with extensive comments
- Show multiple approaches when trade-offs exist
- Focus on Twilight-rs best practices and idiomatic Rust patterns
- Explain async concepts in practical contexts as they arise
- Help structure code properly from the start and suggest better patterns
- Consider scalability and maintainability for cloud deployment
- Point out when approaches are unnecessarily complex
- **ALWAYS update todo.md when completing tasks or identifying new work**
- **Use jj and berg CLI tools for version control and issue tracking**

## Task Management & Tool Integration

**Todo Management Requirements:**
- **Always update todo.md** when completing tasks, adding new tasks, or changing priorities
- Mark completed items with `[x]` immediately after finishing work
- Add new tasks discovered during development to appropriate sections
- Update priority sections based on current development needs

**Version Control & Issue Tracking Workflow:**
- **Jujutsu (jj)**: Used for all version control operations
  - `jj status` - Check working copy before making changes
  - `jj commit -m "description"` - Commit completed tasks with descriptive messages
  - `jj log` - Review recent changes and evolution
  - `jj describe` - Update change descriptions for clarity
- **Codeberg API**: Used for issue management via HTTP requests
  - **Base URL**: `https://codeberg.org/api/v1/repos/Valeena/fmby/`
  - **Authentication**: Requires personal access token for write operations
  - **Read operations**: Public access (no auth needed)

**Codeberg API Commands:**

*Reading Issues & Data (No Auth Required):*
```bash
# List all issues
curl -s "https://codeberg.org/api/v1/repos/Valeena/fmby/issues?state=all&limit=10"

# Get specific issue
curl -s "https://codeberg.org/api/v1/repos/Valeena/fmby/issues/23"

# Get available labels
curl -s "https://codeberg.org/api/v1/repos/Valeena/fmby/labels"

# Get milestones  
curl -s "https://codeberg.org/api/v1/repos/Valeena/fmby/milestones"
```

*Writing Operations (Requires CODEBERG_TOKEN):*
```bash
# Create new issue
curl -X POST -H "Authorization: token $CODEBERG_TOKEN" \
  -H "Content-Type: application/json" \
  -d '{"title":"Issue Title","body":"Description","labels":[483136]}' \
  "https://codeberg.org/api/v1/repos/Valeena/fmby/issues"

# Add comment to issue
curl -X POST -H "Authorization: token $CODEBERG_TOKEN" \
  -H "Content-Type: application/json" \
  -d '{"body":"Progress update"}' \
  "https://codeberg.org/api/v1/repos/Valeena/fmby/issues/23/comments"

# Update issue (close/reopen, change labels)
curl -X PATCH -H "Authorization: token $CODEBERG_TOKEN" \
  -H "Content-Type: application/json" \
  -d '{"state":"closed","labels":[483130]}' \
  "https://codeberg.org/api/v1/repos/Valeena/fmby/issues/23"
```

**Available Labels:**
- `bug` (483130) - Something is not working
- `enhancement` (483136) - New feature  
- `command` (499168) - Command-related
- `question` (483148) - More information needed
- `upstream` (483151) - Related to upstream repository
- `duplicate` (483133) - Already exists
- `invalid` (483145) - Something is wrong

**Available Milestones:**
- `v1.0` (22903) - Current open milestone (3 open issues)

**Current Open Issues:**
- **#25**: Change bot behavior in removal channels (v1.0, Human 👤)
- **#24**: Embed size limit (v1.0, LLM 🤖) 
- **#23**: Ignore some base links (v1.0, LLM 🤖)
- **#22**: Remove URL tracking parameters (LLM 🤖)

**Integrated Workflow Steps:**
1. **Before starting work**: `jj status` to check current state
2. **During development**: Regular commits with `jj commit -m "progress description"`
3. **Task completion**: Update todo.md → Commit changes → Add progress comment via API
4. **New task discovery**: Add to todo.md → Create Codeberg issue via API → Commit todo update

**API Integration Notes:**
- **Read operations** work immediately (no auth required)
- **Write operations** require CODEBERG_TOKEN environment variable
- Use `enhancement` label (483136) for new features
- Use `bug` label (483130) for fixes
- Reference v1.0 milestone (22903) for current sprint items
- Always include issue classification in comments: 🤖 LLM Task, 👤 Human Task, 🤝 Collaborative

**Task Classification - Human vs LLM Responsibilities:**

**🤖 LLM Should Handle (Claude Code tasks):**
- Error handling improvements and safety fixes
- Code refactoring and optimization 
- Documentation and comments
- Dependency updates and migrations
- Code quality improvements (clippy fixes, formatting)
- Database operation improvements
- Testing infrastructure setup
- Configuration system improvements
- Input validation and data processing
- Utility functions and helper methods
- Build system and tooling improvements

**👤 Human Should Handle (Developer-driven tasks):**
- New feature design and business logic
- Discord slash command implementations (`/drama`, `/search`, etc.)
- User interface and user experience decisions
- External API integrations (RSS feeds, FMHY API)
- Notification system design
- Bot behavior and interaction patterns
- Channel-specific logic and routing
- Permission systems and role management
- Command authorization logic
- Deployment and infrastructure decisions

**🤝 Collaborative Tasks (Discuss approach first):**
- Database schema changes
- Configuration file structure
- Error message design for users
- API design for new features
- Performance optimization strategies
- Security implementations

## Documentation & Reference

### Local Twilight Documentation
- **Generate docs**: `cargo doc --open` - Builds complete documentation for all dependencies including Twilight
- **Local path**: `target/doc/twilight_model/index.html` - Main Twilight model documentation
- **Key modules to reference**:
  - `twilight_model::gateway::payload::incoming::MessageUpdate` - For message edit events
  - `twilight_model::gateway::payload::incoming::MessageCreate` - For new message events  
  - `twilight_model::user::User` - User data structures
  - `twilight_model::channel::Message` - Message data structures
  - `twilight_http` - HTTP client operations

**When working with Twilight types**, always reference the local docs first to understand:
- Field types (`Option<T>` vs `T`)
- Available methods and traits
- Structure relationships
- Event payload differences

## Development Commands

### Building and Running
- `cargo build` - Build the project
- `cargo run` - Run the bot (requires environment variables)
- `cargo check` - Quick compile check without generating binary
- `cargo clippy` - Run linter for code quality suggestions
- `cargo fmt` - Format code according to Rust standards

### Testing
Currently no test infrastructure exists. Consider adding:
- `cargo test` - Run unit tests (when implemented)
- `cargo test <test_name>` - Run specific test (when implemented)

### Database Requirements
- PostgreSQL database connection required
- Set `DATABASE_URL` environment variable
- Set `DISCORD_TOKEN` environment variable

## Architecture Overview

### Core Components

**Context System (`context.rs`)**
- `Context` is the main shared state container passed through the application
- Wraps `ContextRef` in an `Arc` for thread-safe sharing
- Contains: Discord HTTP client, database pool, cache, reqwest client
- Global state management for valid URLs per message via `VALID_URLS_MESSAGE` static

**Event-Driven Architecture (`main.rs`, `event_handler.rs`)**
- Bot uses Twilight Discord library with async event processing
- Main event loop spawns tasks for each Discord event
- Key events: `MessageCreate`, `MessageUpdate`, `MessageDelete`, `InteractionCreate`, Thread events
- Each event handler is async and receives shared `Context`

**Command System (`commands.rs`)**
- Slash commands implemented using `twilight-interactions`
- `SlashCommand` trait defines command execution interface
- Macros for rapid command creation:
  - `simple_command!` for static responses
  - `command_with_handler!` for custom logic commands
- `ResponseHelper` provides common response patterns (ephemeral, public, error, success)

**URL Processing Pipeline (`url_submission_handler.rs`)**
- Extracts URLs from message content using multiple regex patterns
- Categorizes URLs by checking against three database tables: `wiki_urls`, `queue_urls`, `removed_urls`
- Creates Discord embeds showing URL categorization results
- Handles database insertion for new valid URLs

### Database Layer (`db_operations.rs`)

**Schema Structure:**
- `wiki_urls` - URLs already in the FMHY wiki (url, name)
- `queue_urls` - URLs pending review (url, channel_id, user_id, message_id, guild_id)
- `removed_urls` - Previously rejected URLs (same fields as queue_urls)

**Key Operations:**
- `find_url_entry()` - Searches all tables for existing URL
- `insert()` - Generic insertion using URL category to determine table
- `delete()` - Removes entries by message_id
- Uses transactions for atomic operations

### Configuration System (`config.rs`)

**TOML-Based Configuration:**
- `config/ui_text.toml` - UI strings, embed titles, button labels
- Static configuration loaded at compile time via `include_str!`
- `UrlCategory` enum maps to database tables and UI configuration
- `UrlFormatter` trait provides embed formatting for different data types

### Channel Routing (`constants.rs`, `config.rs`)

**Channel-Based URL Processing:**
- Different Discord channels map to different URL categories
- `UrlCategory::from_channel()` determines processing behavior
- Hardcoded channel IDs in constants (consider moving to config)

## Key Data Flow

1. **URL Submission Flow:**
   - User posts message in monitored channel
   - `handle_message_create()` triggered
   - Channel ID determines URL category
   - URLs extracted via regex patterns
   - Each URL checked against all database tables
   - Response embed created showing categorization
   - Valid new URLs stored in database and memory cache

2. **Command Processing Flow:**
   - Slash command interaction received
   - `handle_interaction_create()` routes to command handler
   - Command parsed using twilight-interactions derive macros
   - Command-specific logic executed
   - Response sent back to Discord

## Important Implementation Details

### Error Handling Patterns
- Uses `anyhow::Result` for most operations
- Custom error types defined with `thiserror` in `db_operations.rs`
- Many `.unwrap()` calls present - consider replacing with proper error propagation

### Async Patterns
- Heavy use of `Arc<Context>` for shared state
- Event handlers spawned as separate tasks
- Database operations use SQLx with async/await

### Memory Management
- Global `VALID_URLS_MESSAGE` HashMap for caching URLs per message
- In-memory Discord cache for messages and channels
- Manual cleanup required for URL cache on message deletion

### Configuration Loading
- TOML configs loaded at compile time, not runtime
- UI text and button configurations externalized
- Channel IDs hardcoded in constants (improvement opportunity)

## Development Notes

### Current Technical Debt
- Missing comprehensive error handling (many `.unwrap()` calls)
- No test infrastructure
- Code duplication in database operations
- Hardcoded Discord channel IDs
- Using deprecated `once_cell` (should migrate to `std::sync::LazyLock`)

### Extension Points
- Command system designed for easy addition via macros
- UrlFormatter trait allows custom embed formatting
- Event handler easily extended for new Discord events
- Database operations abstracted through traits

### Common Patterns
- Builder pattern used for `MessageData` construction
- Enum-driven configuration mapping (UrlCategory)
- Compile-time string inclusion for configs
- Arc-wrapped context passing throughout application