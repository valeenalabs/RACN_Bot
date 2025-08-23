This bot is intended to be used in the Discord server of [FMHY](https://fmhy.net). 
# Feature List

**Legend**
- ⚙️ - Work In Progress
### Interaction in Submissions Channels

- The bot will now work with a queue system. When a new link is submitted, it will :
	-  Channels/threads where this will work :
		- [x] add-links
		- [x] link-testing
		- [x] nsfw-add-links
		- [x] non-eng
		- [x] early-dev
	- Ignore certain root domains (ex: github, reddit, etc)
	-  Check if the link is already in queue
		- If it is, the bot will...
			- [x] Reply to the user with the link of the submission
			- [ ] The reply will have buttons to delete either a) user & bot message or b) only bot message
		- If it is not...
			- [x] The link will be added to the queue database
			- [x] The bot will react with ✅
- When a link is submitted in remove-sites or dead-sites, the bot will :
	- Check if the link is already in queue
		- If it is, the bot will...
			- [x] Reply to the user with the link of the submission
				- [ ] Users are gonna be able to disable this feature for themselves
			- [ ] Have a button to remove the message from the queue
			- [x] Have a button to delete the user message and the bot reply
			- [ ] Have a button to delete the bot reply only
		- If it isn't, the bot will...
			- [ ] The link will be added to the removed URLs database
			- [ ] The bot will react with ✅
			 
## Other Features

- On startup
	- [x] The bot will check for any missed messages. 
	- [x] It will ignore any messages with the ✋ reaction.
- Answer in DMs
	- [ ] To links
- [ ] Notify users when their link-testing submission was approved or rejected (opt in)
- [ ] Notify users when their suggestion was approved or rejected (opt in)
- [x] When a user will react with 🔖 (emoji looks different on discord), the bot will send a DM to the user with an embed containing the message, its content, and the link of the messagi s tis
- Replacing FreeStuff bot
	- Post about...
		- [ ] Free to Keep Games
		- [ ] Free for the weekend games
		- [ ] Free DLCs
		- [ ] Free Software
	- Sort by platform...
		- [ ] Steam
		- [ ] itch.io
		- [ ] Game Pass
		- [ ] Prime Gaming
	- Toggle notifications (command)
	- [ ] Add a ProtonDB status reference
## Commands List

### Entertainment

-  [ ] /drama [default: new,  og/original]- Generates funny drama
	- [x] piracy (original)
	- [ ] fmhy
	- [ ] boring
- [ ] /meme - Will send a funny meme (will only work in explodives)
- [ ] /comic [garfield, ...] - Will send a random comic from the selection
	- [ ] garfield
- [ ] Generates wordcloud from the channel's message history
	- [x] Basic command (fetches 75 msg)
	- [ ] Number of messages to fetch as arg
	- [ ] Fix the random errors
### Wiki
- [ ] /list
- [ ] /url-counter [all, category name] - the bot will reply with the number of urls
	- [x] option: all ✅ 2025-08-23
	- [ ] option: category name
- [ ] /check-link (or /verify-link?) - user can use this command to check the validity of a link and the bot will answer with an ephemeral message
- [x] /search ✅ 2025-08-23
### Utils

- [ ] /fixembeb
- [ ] /removetracker
### RSS

- [x] /rss add [rss feed url, name]
- [ ] /rss remove [rss feed url or name ]
- [ ] /rss list [will list all the rss feeds currently added]
### Settings

### Global
- [ ] /fmby set name [bot name] - Set the bot name
- [ ] /fmby set rp [text] - Set the bot Rich Presence Status
### User
- [ ] /settings ...
### Dev/admin

- [ ] /fmby refreshdb - Will trigger a manual fetch for the wiki URLs
- [ ] /fmby restart - Will restart the bot
## Suggested Features

Those are suggested features that I am not sure yet about

- Send a message in a thread about movie releases on Bluray or streaming services ([suggested by topfraggerna](https://discord.com/channels/956006107564879872/1397658354654121984/1406900480055054356))
- Fortune cookie