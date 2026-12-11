use std::str::FromStr;

use poise::{ChoiceParameter};
use serenity::builder::EditMessage;

use crate::{constants::GAMBA_ERR_DAILY_NOT_ROLLED, data::{BotError, Context}, games::Reaction, util::{ContextExtensions, context::get_context_data}};

/// Initiate a gamba roll
#[poise::command(slash_command)]
pub async fn gamba(ctx: Context<'_>) -> Result<(), BotError> {
    let (guild_id, channel_id, user) = get_context_data(&ctx).await?;

    let rarity_set = ctx
        .data()
        .rarity_set();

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
                let result = gamba_instance.game_context
                    .lock()
                    .unwrap().game_state
                    .initiate_gamba(&user.id, gamba.game(), rarity_set);

                result.and_then(|g| gamba
                    .restart(
                        gamba_instance,
                        ctx,
                        channel_id.clone(),
                        message_id.clone())
                    .map(|_| g))
            },
            None => {
                let gamba_instance = gamba.running_instance(
                    ctx,
                    channel_id,
                    message_id);

                let result = gamba_instance.game_context
                    .lock()
                    .unwrap().game_state
                    .initiate_gamba(&user.id, gamba.game(), rarity_set);

                gamba_games.insert(guild_id, gamba_instance);

                result
            }
        }
    };

    channel_id.edit_message(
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
    let (guild_id, _, user) = get_context_data(&ctx).await?;

    let reaction = Reaction::from_str(&emoji)?;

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
    let (guild_id, _, user) = get_context_data(&ctx).await?;

    let bot_ctx = ctx
        .data()
        .bot_context();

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
                let gamba_instance = gamba.new_instance(bot_ctx);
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
    let (guild_id, _, _) = get_context_data(&ctx).await?;

    let result: String = {
        let bot_context = ctx
            .data()
            .bot_context();

        let gamba = ctx
            .data()
            .gamba();

        let mut gamba_games = gamba.games();

        match gamba_games.get_mut(&guild_id) {
            Some(gamba_game) => gamba_game.game_context
                .lock()
                .unwrap().game_state
                .get_info(option, gamba.game(), bot_context.rarity_set()),
            None => {
                let gamba_instance = gamba.new_instance(bot_context.clone());

                let info = gamba_instance.game_context
                    .lock()
                    .unwrap().game_state
                    .get_info(option, gamba.game(), bot_context.rarity_set());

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
    Odds,
    HowToPlay,
}
