use crate::Context;
use crate::commands::{CommandHandler, CommandRunner, send_response};
use crate::config::PiracyDrama;
use anyhow::{Context as AnyhowContext, Result};
use lazy_static::lazy_static;
use regex::Regex;
use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::sync::Arc;
use tracing::{error, info, warn};
use twilight_interactions::command::{CommandModel, CommandOption, CreateCommand, CreateOption};
use twilight_model::http::attachment::Attachment;
use twilight_model::http::interaction::{InteractionResponse, InteractionResponseType};
use twilight_model::id::Id;
use twilight_model::id::marker::ChannelMarker;
use twilight_model::{
    application::interaction::application_command::CommandData,
    gateway::payload::incoming::InteractionCreate,
};
use twilight_util::builder::InteractionResponseDataBuilder;
use wordcloud_rs::*;

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "fun", desc = "Fun commands")]
#[allow(dead_code)]
pub enum EntertainmentCommand {
    #[command(name = "drama")]
    Drama(DramaCommand),
    #[command(name = "comic")]
    Comic(ComicCommand),
    #[command(name = "wordcloud")]
    WordCloud(WordCloudCommand),
}

impl CommandHandler for EntertainmentCommand {
    async fn handle(
        interaction: InteractionCreate,
        data: CommandData,
        ctx: Arc<Context>,
    ) -> Result<()> {
        let command = Self::from_interaction(data.into()).with_context(|| {
            "failed to parse command \
		data"
        })?;

        match command {
            Self::Drama(command) => command.run(interaction, ctx).await,
            Self::Comic(command) => command.run(interaction, ctx).await,
            Self::WordCloud(command) => command.run(interaction, ctx).await,
        }
    }
}

#[derive(Debug, PartialEq, Default, CommandOption, CreateOption)]
enum DramaType {
    #[option(name = "fmhy", value = "fmhy")]
    Fmhy,
    #[default]
    #[option(name = "piracy", value = "piracy")]
    Piracy,
    #[option(name = "boring", value = "boring")]
    Boring,
}

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "drama", desc = "drama command")]
#[allow(dead_code)]
pub struct DramaCommand {
    /// Type of drama
    drama_type: DramaType,
}

impl CommandRunner for DramaCommand {
    async fn run(&self, interaction: InteractionCreate, ctx: Arc<Context>) -> Result<()> {
        let data = interaction.data.clone().unwrap();
        let user_id = interaction.member.clone().unwrap().user.unwrap().id.get();
        info!("{data:?}");
        if self.drama_type == DramaType::Piracy {
            send_response(
                interaction,
                ctx,
                PiracyDrama::generate_drama().as_str(),
                false,
            )
            .await?
        } else if self.drama_type == DramaType::Boring {
            let boring_drama_phrases: Vec<&str> = vec![
                "The quarterly reports don't lie, Margaret.",
                "You can't just waltz back into this office like nothing happened.",
                "I've been waiting by the phone for three days.",
                "The merger changes everything between us.",
                "Your father would be disappointed in the choices you've made.",
                "I saw you at the coffee shop with him yesterday.",
                "The promotion should have been mine, and you know it.",
                "We need to talk about what happened at the company retreat.",
                "I found the letter you wrote but never sent.",
                "The board of directors has made their decision.",
                "You promised me you'd be there for the presentation.",
                "I can't keep covering for your mistakes, David.",
                "The insurance claim was denied again.",
                "Your mother called about the family dinner next Sunday.",
                "I've been thinking about what you said in the elevator.",
                "The lease on the downtown office expires next month.",
                "You left your reading glasses in my car again.",
                "The accountant found discrepancies in last month's budget.",
                "I heard you're transferring to the Seattle branch.",
                "We've been neighbors for twelve years, and this is how it ends?",
                "The committee meeting has been moved to Thursday.",
                "I never should have trusted you with the Peterson account.",
                "Your parking spot assignment has been revoked.",
                "The annual performance review is next week.",
                "I saw the email you sent to HR about me.",
                "The copier repair technician is coming tomorrow.",
                "You missed the deadline for the Henderson proposal.",
                "I found your umbrella in the conference room.",
                "The new intern reminds me of you when you started here.",
                "Your expense report from last month was rejected.",
                "I can't believe you forgot about the client lunch.",
                "The building maintenance crew needs access to your office.",
                "You never returned my stapler from three months ago.",
                "The parking garage rates are increasing next quarter.",
                "I heard you're taking vacation time during the busy season.",
                "Your computer password expires in two days.",
                "The office holiday party planning committee needs volunteers.",
                "I saw you leaving early again on Friday.",
                "The new dress code policy affects everyone in our department.",
                "You left the conference room projector on all weekend.",
                "I can't cover your shift at the trade show booth.",
                "The supply closet inventory doesn't match the records.",
                "Your dental appointment conflicts with the team meeting.",
                "I found your coffee mug in the break room sink again.",
                "The fire drill evacuation route has changed.",
                "You never submitted your timesheet for approval.",
                "The office thermostat is broken on our floor.",
                "I heard you're carpooling with someone from accounting.",
                "Your library books are three weeks overdue.",
                "The printer toner needs to be replaced before Monday.",
                "I can't believe you ordered lunch without asking anyone else.",
                "The security badge reader is malfunctioning near your cubicle.",
                "You forgot to water the office plants again.",
                "The monthly safety training is mandatory for all employees.",
                "I saw you using the executive bathroom yesterday.",
                "Your subscription to the industry magazine expired.",
                "The office recycling bins haven't been emptied in weeks.",
                "You left your lunch in the refrigerator over the weekend.",
                "The elevator inspection is scheduled for tomorrow morning.",
                "I can't find the backup files you promised to organize.",
                "Your business cards have the old company logo.",
                "The conference call audio quality was terrible on your end.",
                "You never responded to the team building survey.",
                "The office supply budget has been reduced by fifteen percent.",
                "I heard you're switching to the morning yoga class.",
                "Your desk lamp has been flickering for two weeks.",
                "The client feedback forms need to be processed by Friday.",
                "You missed the mandatory diversity training session.",
                "The office coffee machine is out of order again.",
                "I can't believe you scheduled a personal call during work hours.",
                "Your parking permit renewal notice is on your desk.",
                "The team lunch reservation was cancelled due to your absence.",
                "You left the office door unlocked when you left yesterday.",
                "The new employee handbook has updated vacation policies.",
                "I saw you taking extra napkins from the cafeteria.",
                "Your computer monitor brightness is disturbing other workers.",
                "The office book club selection for next month is due.",
                "You forgot to sign out the company vehicle logbook.",
                "The quarterly team photo session is next Tuesday.",
                "I can't locate the files you borrowed from my cabinet.",
                "Your health insurance enrollment period ends tomorrow.",
                "The office potluck signup sheet is missing your contribution.",
                "You left the copier paper tray empty after your print job.",
                "The building security cameras captured you leaving late.",
                "I heard you're switching from decaf to regular coffee.",
                "Your desk phone voicemail box is completely full.",
                "The office emergency contact information needs updating.",
                "You never returned the borrowed extension cord.",
                "The monthly department newsletter deadline is approaching.",
                "I can't believe you used the last of the printer paper.",
                "Your cubicle decorations violate the new workplace guidelines.",
                "The office first aid kit is missing several items.",
                "You forgot to lock your computer screen during lunch break.",
                "The annual office supply order form is due next week.",
                "I saw you adjusting the conference room temperature again.",
                "Your professional development seminar request was denied.",
                "The office suggestion box hasn't been checked in months.",
                "You left your car windows down in the parking lot.",
                "The team building retreat location has been changed.",
                "I can't find the meeting notes you promised to distribute.",
                "Your office chair height adjustment is squeaking loudly.",
                "The company picnic volunteer coordination meeting is tomorrow.",
                "You never submitted your reimbursement receipts from the conference.",
                "The office bulletin board announcements are three months old.",
                "I heard you're switching to the afternoon fitness class.",
                "Your desk drawer lock mechanism appears to be broken.",
                "The quarterly performance metrics spreadsheet needs your input.",
                "You left the break room microwave door open overnight.",
                "The office plant watering schedule rotation includes your name.",
            ];

            let drama = boring_drama_phrases[fastrand::usize(..boring_drama_phrases.len())];

            send_response(interaction, ctx, drama, false).await?
        } else if self.drama_type == DramaType::Fmhy {
            if user_id == 1224684483542913055 {
                let phrases: Vec<&str> = vec![
                    "seriously, what the hell is wrong with you?",
                    "oh for fuck's sake, not this again...",
                    "broooooo, come on...",
                    "nah, still broken",
                    "get lost",
                    "why am I even wasting my time here?",
                    "listen jackass, I already explained this...",
                    "jesus christ, figure it out yourself",
                    "yooooo, chill out man...",
                    "not happening, try again later",
                    "cobra, i told you...",
                    "man, do you think im a fuckin magician or what?",
                    "duuuudeeeee...",
                    "nope, not yet",
                    "go away",
                    "why do i even bother to answer you?",
                    "are you out of your damn mind?",
                    "duuuude, seriously?",
                    "nope, still broken as hell",
                    "fuck off",
                    "how many times do I have to explain this shit?",
                ];

                let answer = phrases[fastrand::usize(..phrases.len())];

                send_response(interaction, ctx, answer, false).await?;
            } else {
                let phrases: Vec<&str> = vec![
                    "dude, are you even listening to me?",
                    "what part of 'no' don't you understand?",
                    "ohhhh my godddd...",
                    "still fucked, thanks for asking",
                    "beat it",
                    "do I look like I give a shit?",
                    "look genius, it doesn't work that way...",
                    "are you kidding me right now?",
                    "maaaaan, this is ridiculous...",
                    "negative, ghost rider",
                    "piss off",
                    "why don't you use your brain for once?",
                    "christ, you're dense...",
                    "hell no, not today",
                    "scram",
                    "what makes you think I care?",
                    "listen dipshit, pay attention...",
                    "unfuckingbelievable...",
                    "yeahhhhh, no...",
                    "move along, nothing to see here",
                ];

                let answer = phrases[fastrand::usize(..phrases.len())];

                send_response(interaction, ctx, answer, false).await?;
            }
        }

        Ok(())
    }
}

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "comic", desc = "desc")]
#[allow(dead_code)]
pub struct ComicCommand;

impl CommandRunner for ComicCommand {
    async fn run(&self, interaction: InteractionCreate, ctx: Arc<Context>) -> Result<()> {
        let content = "go away, i have nothing for you now";
        send_response(interaction, ctx, content, false).await
    }
}

#[derive(CommandModel, CreateCommand, Debug)]
#[command(
    name = "wordcloud",
    desc = "Generate word cloud from channel's message history"
)]
#[allow(dead_code)]
pub struct WordCloudCommand;

impl CommandRunner for WordCloudCommand {
    async fn run(&self, interaction: InteractionCreate, ctx: Arc<Context>) -> Result<()> {
        let channel = interaction.channel.clone().unwrap().id;

        let wordcloud = generate_wordcloud(ctx.clone(), channel).await?;

        let response_data = InteractionResponseDataBuilder::new()
            .attachments([wordcloud])
            .build();

        let response = InteractionResponse {
            kind: InteractionResponseType::ChannelMessageWithSource,
            data: Some(response_data),
        };

        ctx.http
            .interaction(interaction.application_id)
            .create_response(interaction.id, &interaction.token, &response)
            .await?;
        Ok(())
    }
}

// Global regex for tokenization - compiled once for efficiency
lazy_static! {
    static ref RE_TOKEN: Regex = Regex::new(r"\w+").unwrap();
}

/// Custom tokenizer function required by wordcloud-rs
/// Converts text into (Token, frequency) pairs
fn tokenize(text: String) -> Vec<(Token, f32)> {
    let mut counts: HashMap<String, usize> = HashMap::new();

    // Extract all words using regex and count their frequencies
    for token in RE_TOKEN.find_iter(&text) {
        *counts.entry(token.as_str().to_string()).or_default() += 1;
    }

    // Convert to the format expected by wordcloud-rs: (Token, frequency)
    counts
        .into_iter()
        .map(|(word, count)| (Token::Text(word), count as f32))
        .collect()
}

async fn generate_wordcloud(
    ctx: Arc<Context>,
    channel_id: Id<ChannelMarker>,
) -> Result<Attachment> {
    let channel: Id<ChannelMarker> = channel_id;

    let messages = match ctx.http.channel_messages(channel).limit(75).await {
        Ok(msgs) => {
            tracing::debug!("Successfully fetched messages");
            msgs
        }
        Err(e) => {
            error!("Failed to fetch messages: {}", e);
            return Err(e.into());
        }
    };

    let message_models = match messages.model().await {
        Ok(models) => models,
        Err(e) => {
            error!("Failed to convert messages to model: {}", e);
            return Err(e.into());
        }
    };

    // Collect all message content into a single string
    tracing::debug!("Joining message content...");
    let messages_text = message_models
        .iter()
        .map(|m| m.content.as_str())
        .collect::<Vec<_>>()
        .join("\n");

    // Tokenize the text using our custom tokenizer
    let tokens = tokenize(messages_text);

    // Generate the word cloud using wordcloud-rs
    let wc = match std::panic::catch_unwind(|| WordCloud::new().generate(tokens)) {
        Ok(wordcloud) => {
            tracing::debug!("Successfully generated word cloud");
            wordcloud
        }
        Err(_) => {
            error!("WordCloud generation panicked");
            return Err(anyhow::anyhow!("WordCloud generation failed"));
        }
    };

    // Save to a temporary file first, then read into bytes
    let temp_path = "temp_wordcloud.png";
    tracing::debug!("Saving word cloud to: {}", temp_path);

    if let Err(e) = wc.save(temp_path) {
        error!("Failed to save word cloud: {}", e);
        return Err(e.into());
    }

    // Read the saved file into bytes
    let png_bytes = match fs::read(temp_path) {
        Ok(bytes) => {
            tracing::debug!("Successfully read {} bytes", bytes.len());
            bytes
        }
        Err(e) => {
            error!("Failed to read word cloud file: {}", e);
            return Err(e.into());
        }
    };

    // Clean up the temporary file
    if Path::new(temp_path).exists() {
        if let Err(e) = fs::remove_file(temp_path) {
            warn!("Failed to remove temporary file: {}", e);
        } else {
            tracing::debug!("Cleaned up temporary files");
        }
    }

    let attachment = Attachment {
        id: 1u64,
        filename: "wordcloud.png".to_string(),
        description: Some("Generated word cloud from channel messages".to_string()),
        file: png_bytes,
    };

    Ok(attachment)
}
