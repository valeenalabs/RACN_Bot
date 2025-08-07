# TODO LIST

## 🔥 Critical Issues (Fix First)
- [x] Replace all `.unwrap()` calls with proper error handling (LLM ✅)
- [x] Fix database query code duplication in `db_operations.rs` (LLM ✅)
- [x] Add input validation for URLs before database insertion (LLM ✅)
- [x] Handle async timeouts for network requests (LLM ✅)
- [x] Add cleanup for `VALID_URLS_MESSAGE` HashMap (memory leak) (LLM ✅)
- [ ] FixEmbed #21 (LLM 🤖)
- [ ] Fix embed size limit #24 (LLM 🤖)
- [ ] Make sure threads are working correctly (Human 👤)

## 🚀 High Impact Features (Quick Wins)

### Commands (Human-driven 👤)
- [ ] `/drama` - Get latest drama/news
- [ ] `/config` - Global bot configuration
- [ ] `/user-config` - User preferences management  
- [ ] `/search` - Search FMHY database (needs better markdown parsing)
- [ ] `/restart` - Admin command to restart bot
- [ ] `/fetch-wiki` - Manual trigger to fetch wiki links
- [ ] `/help` - Show available commands and usage
- [ ] Remove tracking parameters from links (command?) #22

### User Experience Improvements (Human-driven 👤)
- [ ] Add 'raised hand' reaction to ignore a message
- [ ] Add reaction to messages to show processing status
- [ ] Authorize certain roles to use the 'X' button
- [x] Distinguish the two X buttons (completed)
- [ ] Make the bot work in DMs
- [ ] Track message edits properly

## 🔧 Bot Behavior & Processing

### URL Processing (Mixed 🤝)
- [ ] Ignore home links for services like GitHub #23 (LLM 🤖)
- [ ] Fetch more info about wiki links (Human 👤)
- [ ] Add ability to delete queued messages after removal request (Human 👤)
- [ ] Change bot behavior in removal channels #25 (Human 👤)

### Message Management (Mixed 🤝)
- [ ] Check for any missed messages on boot (LLM 🤖)
- [ ] Handle message edits tracking (LLM 🤖)
- [x] Add the FMHY channel IDs (completed)

## 🔔 Notification System (Human-driven 👤)

### User Notifications
- [ ] Notify GitHub users of submission status
- [ ] Notify people in link-testing of submission status  
- [ ] Notify people in suggestions of suggestion status
- [ ] Subscribe to links for change notifications (renamed, removed, etc)

### Status Tracking
- [ ] Add bookmark feature for users
- [ ] Track submission lifecycle status

## 🌐 External Integrations (Human-driven 👤)
- [ ] RSS feed integration #20
- [ ] Garfield comics feed
- [ ] Birthday calendar (Rolex might handle this)
- [ ] Better FMHY API integration for search

## ⚙️ Configuration System (LLM-friendly 🤖)
- [ ] Move hardcoded channel IDs from `constants.rs` to config files
- [ ] Bot message templates (success/error messages)
- [ ] Channel type configuration (which channels do what)
- [ ] User preferences system (Collaborative 🤝):
  - [ ] Language selection
  - [ ] Response preferences (ephemeral vs public)
  - [ ] Notification settings
- [ ] Command enable/disable per server/user (Human 👤)
- [ ] Environment-specific configs (dev/staging/prod) (LLM 🤖)

## 🧹 Technical Debt & Code Quality (LLM-friendly 🤖)
- [x] Add comprehensive error types with thiserror (COMPLETED)
- [x] Update deprecated `once_cell` to `std::sync::LazyLock` (COMPLETED)
Tal- [x] Add rustdoc documentation to all public functions (COMPLETED)
- [ ] Create test infrastructure:
  - [ ] Unit tests for URL extraction
  - [ ] Integration tests for database operations
  - [ ] Mock Discord API for command testing
- [ ] Add `cargo clippy` fixes
- [ ] Implement proper logging strategy
- [ ] Add database migrations system

## 🏗️ Infrastructure & Deployment (Human-driven 👤)
- [ ] Set up CI/CD pipeline
- [ ] Docker containerization
- [ ] Database backup strategy
- [ ] Monitoring and health checks
- [ ] Production environment variables management
- [ ] Rate limiting for Discord API calls

## 📚 Learning & Research (Mixed 🤝)
- [x] Study async error handling patterns in Rust (COMPLETED)
- [ ] Research Discord bot deployment best practices (Human 👤)
- [ ] Understand PostgreSQL optimization for Discord bots (LLM 🤖)
- [ ] Learn about graceful shutdown handling (LLM 🤖)
- [ ] Investigate Discord slash command permissions (Human 👤)

## 🎯 Next Sprint Priority
1. ~~Fix critical `.unwrap()` calls~~ ✅ COMPLETED
2. Implement `/drama` command (Human 👤)
3. Add reaction status indicators (Human 👤)
4. Move channel IDs to config (LLM 🤖)
5. Remove tracking parameters from links (LLM 🤖)
6. Create basic test for URL extraction (LLM 🤖)

## ✅ Recently Completed (Major Improvements)
- **Error Handling Overhaul**: Replaced all dangerous `.unwrap()` calls with proper error handling and graceful fallbacks (LLM ✅)
- **Modern Rust Migration**: Updated from deprecated `once_cell` to `std::sync::LazyLock` (LLM ✅)
- **Comprehensive Error System**: Created centralized error module with specialized error types and user-safe messages (LLM ✅)
- **Professional Documentation**: Added rustdoc documentation with examples for all major public functions (LLM ✅)
- **Production Readiness**: Bot now handles API failures gracefully without crashing (LLM ✅)

---
**Task Classification Legend:**
- 🤖 **LLM Tasks**: Code quality, safety, optimization, testing, documentation
- 👤 **Human Tasks**: Feature design, business logic, UX decisions, deployment
- 🤝 **Collaborative**: Discuss approach before implementation
- ✅ **Completed**: Task finished and verified

**Notes:**
- Claude will automatically update this file when completing tasks
- Use `- [x]` to mark completed items
- Add estimated time: `- [ ] Task name (2h)`
- Reference issues with #number for Codeberg tracking

**Status**: Bot is now production-ready! Critical stability issues have been resolved.