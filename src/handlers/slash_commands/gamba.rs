use std::{str::FromStr, thread, time::Duration};

use poise::{ChoiceParameter, CreateReply, SlashArgument};
use serenity::{all::prelude::CacheHttp, builder::EditMessage, model::id::{GuildId, MessageId}};

use crate::{constants::{CANNOT_GET_GUILD_ID, GAMBA_ERR_DAILY_NOT_ROLLED, GAMBA_ERR_NOT_RUNNING}, data::{BotError, Context}, games::{Gamba, Reaction}, util::ContextExtensions};

/// Initiate a gamba roll
#[poise::command(slash_command)]
pub async fn gamba(ctx: Context<'_>) -> Result<(), BotError> {
    ctx.defer().await?;

    let user = ctx.author();

    println!("Starting gamba for {}", user.name);

    let channel = ctx.guild_channel().await.unwrap();

    let guild_id = ctx
        .guild_id()
        .ok_or(CANNOT_GET_GUILD_ID)?;

    let message_id = ctx
        .say("Starting gamba roll").await?
        .message().await?.id
        .clone();

    let result: Result<EditMessage, BotError> = {
        let gamba = ctx
            .data()
            .gamba();

        let mut gamba_games = gamba.games();
            
        match gamba_games.get_mut(&guild_id) {
            Some(gamba_instance) => {
                println!("Gamba instance found");
                let result = gamba_instance.game_context
                    .lock()
                    .unwrap().game_state
                    .initiate_gamba(&user.id, gamba.game());

                result.and_then(|g| gamba
                    .restart(
                        gamba_instance,
                        ctx,
                        channel.id.clone(),
                        message_id.clone())
                    .map(|_| g))
            },
            None => {
                println!("Creating gamba game");
                let gamba_instance = gamba.running_instance(
                    ctx,
                    channel.id,
                    message_id);

                println!("Initiating gamba roll");
                let result = gamba_instance.game_context
                    .lock()
                    .unwrap().game_state
                    .initiate_gamba(&user.id, gamba.game());

                println!("Inserting gamba game");
                gamba_games.insert(guild_id, gamba_instance);

                result
            }
        }
    };

    channel.edit_message(
        ctx.http(),
        message_id, 
        match result {
            Ok(m) => m,
            Err(e) => EditMessage::new().content(&e.to_string())
        }).await?;

    Ok(())
}

/// Claim a gamba lootbox
#[poise::command(slash_command)]
pub async fn claim(
    ctx: Context<'_>,
    #[description = "Emoji of lootbox"] emoji: String
) -> Result<(), BotError> {
    ctx.defer().await?;

    let reaction = Reaction::from_str(&emoji)?;

    let user = ctx.author();

    let guild_id = ctx
        .guild_id()
        .ok_or(CANNOT_GET_GUILD_ID)?;

    let result = ctx
        .data()
        .gamba()
        .games()
        .get_mut(&guild_id)
        .ok_or("There is no active gamba roll")?.game_context
        .lock()
        .unwrap().game_state
        .is_winner(&user, reaction);
    
    ctx.say(match result {
        Ok(_) => format!("✅ {}: You have successfully claimed!", user.name)
,
        Err(ref e) => format!("❌ {}: {}.", user.name, e.to_string())
    }).await?;

    result
}

/// Reset your roll and claim once a day.
#[poise::command(slash_command)]
pub async fn apply_daily(ctx: Context<'_>) -> Result<(), BotError> {
    ctx.defer().await?;

    let user = ctx.author();

    let guild_id = ctx
        .guild_id()
        .ok_or(CANNOT_GET_GUILD_ID)?;

    let result: Result<(), BotError> = {
        let gamba = ctx
            .data()
            .gamba();

        let mut gamba_games = gamba.games();

        match gamba_games
            .get_mut(&guild_id) {
            Some(gamba_game) => gamba_game.game_context
                .lock()
                .unwrap().game_state
                .apply_daily(&user.id, gamba.game()),
            None => {
                let gamba_instance = gamba.new_instance();
                gamba_games.insert(guild_id, gamba_instance);

                Err(GAMBA_ERR_DAILY_NOT_ROLLED.into())
            }
        }
    };

    ctx.say_or_err(result, format!("{}: Daily applied", user.name)).await?;

    Ok(())
}

/// Gamba information
#[poise::command(slash_command)]
pub async fn gamba_info(
    ctx: Context<'_>,
    option: GambaInfoOption
) -> Result<(), BotError> {
    ctx.defer().await?;

    let guild_id = ctx
        .guild_id()
        .ok_or(CANNOT_GET_GUILD_ID)?;

    let result: String = {
        let gamba = ctx
            .data()
            .gamba();

        let mut gamba_games = gamba.games();

        match gamba_games
            .get_mut(&guild_id) {
            Some(gamba_game) => gamba_game.game_context
                .lock()
                .unwrap().game_state
                .get_info(option, gamba.game()),
            None => {
                let gamba_instance = gamba.new_instance();

                let info = gamba_instance.game_context
                    .lock()
                    .unwrap().game_state
                    .get_info(option, gamba.game());

                gamba_games.insert(guild_id, gamba_instance);

                info
            }
        }
    };

    ctx.say(result).await?;

    Ok(())
}

#[derive(ChoiceParameter)]
pub enum GambaInfoOption {
    LootPool,
    NextReset,
    Rarities,
    HowToPlay,
}
