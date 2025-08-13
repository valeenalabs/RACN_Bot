# Command List

**❗Command names are not set in stone; they're generally the first thing I could think about**

## Entertainment
**📓 Most is based on original bot : https://github.com/fmhy/bot/blob/trunk/src/bot/cogs/fun.py**
- /drama
- /meme
- /comic [garfield, ...]
  - inspiration: https://git.sr.ht/~erk/lasagna/tree/master/item/bot & https://github.com/baptiste0928/twilight-interactions/tree/main/examples/xkcd-bot
- /wordcloud
  - basically this : https://github.com/isaackd/wcloud
- /list https://github.com/fmhy/bot/blob/trunk/src/bot/cogs/wiki.py
## Util
- /check-link
  - user can use this command to check the validity of a link and the bot will answer with an ephemeral message
- /fixembed 
  - based on https://github.com/kenhendricks00/FixEmbed
- /removetracker
  - does this needs to be a cmd?
  - removes the tracking parameter from the received url
  - could be an ephemeral answers/fun.py **
- /search 
  - do a search in the links present in the wiki

## Config

### RSS
- /rss add [rss link]
- /rss remove [rss link]
### User
- /removal-reply [bool]
## Dev
- /dev refresh-db
  - will refresh the links present in the wiki url db