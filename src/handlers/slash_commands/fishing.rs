use std::result;

use serenity::builder::EditMessage;

use crate::{constants::{CANNOT_GET_GUILD_ID, FISHING_ERR_ALREADY_RUNNING}, data::{BotError, Context}, games::Fishing};

/// Initiate a fishing game.
#[poise::command(slash_command)]
pub async fn fishing(ctx: Context<'_>) -> Result<(), BotError> {
    ctx.defer().await?;

    let user = ctx.author();

    println!("Starting fishing for {}", user.name);

    let channel = ctx.guild_channel().await.unwrap();

    let guild_id = ctx
        .guild_id()
        .ok_or((CANNOT_GET_GUILD_ID))?;

    let message_id = ctx
        .say("Starting fishing game...").await?
        .message().await?.id
        .clone();

    let result: Result<(), BotError> = {
        println!("Setting up fishing game");
        let fishing = ctx
            .data()
            .fishing();

        let mut fishing_games = fishing.games();

        match fishing_games.get_mut(&guild_id) {
            Some(fishing_instance) if fishing_instance.is_running() => {
                Err(FISHING_ERR_ALREADY_RUNNING.into())
            },
            Some(fishing_instance) => {
                println!("Restarting fishing");
                let result = fishing_instance.game_context
                    .lock()
                    .unwrap().game_state
                    .add_player(&user);

                println!("Added {}", user.name);

                result.and_then(|f| fishing
                    .restart(
                        fishing_instance,
                        ctx,
                        channel.id.clone(),
                        message_id.clone())
                    .map(|_| f))
            },
            None => {
                println!("Initiating fishing");

                let fishing_game = fishing.running_instance(
                    ctx,
                    channel.id,
                    message_id);

                let result = fishing_game.game_context
                    .lock()
                    .unwrap().game_state
                    .add_player(&user);

                println!("Added {}", user.name);

                fishing_games.insert(guild_id, fishing_game);

                println!("Displaying pond");

                result
            }
        }
    };

    if let Err(e) = result {
        channel.edit_message(
            ctx.http(),
            message_id,
            EditMessage::new()
                .content(format!("Could not starting fishing - {}", e))).await?;
    }

    Ok(())
}

/// Join a fishing game in the current server. Run `/fishing` if no game is occuring
#[poise::command(slash_command)]
pub async fn join_fishing(ctx: Context<'_>) -> Result<(), BotError> {
    ctx.defer().await?;

    let user = ctx.author();

    println!("{} is joining", user.name);
    let guild_id = ctx.guild_id()
        .ok_or("Guild not found")?;

    let result = ctx
            .data()
            .fishing()
            .games()
            .get_mut(&guild_id)
            .and_then(|g| match g.is_running() {
                true => Some(g),
                false => None
            })
            .ok_or(NO_FISHING_GAME)?.game_context
            .lock()
            .unwrap()
            .interact(|x| x.game_state.add_player(&user));

    let msg = match result {
        Ok(_) => format!("{} has started fishing!", user.name),
        Err(e) => e.to_string()
    };

    ctx.say(msg).await?;

    Ok(())
}

/// Leave the fishing pond
#[poise::command(slash_command)]
pub async fn leave_fishing(ctx: Context<'_>) -> Result<(), BotError> {
    ctx.defer().await?;

    let user = ctx.author();

    let guild_id = ctx
        .guild_id()
        .ok_or("Guild not found")?;

    println!("{} is leaving", user.name);

    let result = ctx
        .data()
        .fishing()
        .games()
        .get_mut(&guild_id)
        .ok_or(NO_FISHING_GAME)?.game_context
        .lock()
        .unwrap()
        .interact(|x| x.game_state.remove_player(&user.id));

    let msg = match result {
        Ok(_) => format!("{} has stopped fishing!", user.name),
        Err(e) => e.to_string()
    };

    ctx.say(msg).await?;

    Ok(())
}

const NO_FISHING_GAME: &str = "There is no fishing game going on. Use `/fishing` to start one.";
