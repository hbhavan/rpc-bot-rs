use crate::{data::{Context, BotError}, games::DevGame};

#[poise::command(slash_command)]
pub async fn start_count(
    ctx: Context<'_>,
    key: i32) -> Result<(), BotError> {
    println!("Starting count for {}", key);

    let channel = ctx.guild_channel().await.unwrap();
    let message = channel
        .say(ctx.http(), "Starting count").await
        .expect("Could not reply");

    let result: Result<(), BotError> = {
        let mut counters = ctx
            .data()
            .counters.lock()
            .unwrap();

        let count_key = key as usize;

        match !counters.contains_key(&count_key) {
            true => {
                counters
                    .insert(count_key, DevGame::create_bot_game(
                        ctx,
                        message.id, 
                        channel.id));
                Ok(())
            },
            false => {
                let msg = "Counter already running on this key";

                Err(msg.into())
            }
        }
    };

    let _ = match &result {
        Ok(_) => ctx.say("Count started").await?,
        Err(e) => ctx.say(e.to_string()).await?
    };

    result
}

#[poise::command(slash_command)]
pub async fn end_count(
    ctx: Context<'_>,
    key: i32) -> Result<(), BotError> {
    println!("Ending count for {}", key);

    let result: Result<u8, BotError> = {
        let mut counters = ctx
            .data()
            .counters.lock()
            .unwrap();

        let count_key = key as usize;

        match counters.get_mut(&count_key) {
            Some(counter) => {
                println!("Counter found");
                let count = counter.game_context
                    .lock()
                    .unwrap().game_state
                    .count();

                counter.end();

                Ok(count.clone())
            },
            None => {
                println!("Counter not found");
                let msg = format!("Counter not found for key {}", count_key);

                Err(msg.into())
            }
        }
    };

    let _ = match &result {
        Ok(c) => ctx.say(format!("Count ended. Value - {}", c)).await?,
        Err(e) => ctx.say(e.to_string()).await?
    };

    result.map(|_| ())
}

#[poise::command(slash_command)]
pub async fn read_count(
    ctx: Context<'_>) -> Result<(), BotError> {
    let mut total: u8 = 0;
    for counter in ctx.data().counters.lock().unwrap().iter() {

        let key = counter.0;
        let val = counter.1.game_context
            .lock()
            .unwrap().game_state
            .count();

        let counting = if !counter.1.is_finished() { "Counting" } else { "Stopped" };

        total = val + total;

        println!("{key} - {val} and {counting}");
    }

    let msg = format!("Total: {total}");

    ctx.say(msg).await?;

    Ok(())
}

#[poise::command(slash_command)]
pub async fn is_counting(ctx: Context<'_>) -> Result<(), BotError> {
    println!("Checking for counts");

    let counters_len;
    let _ = {
        let counters = ctx.data().counters.lock().unwrap();

        counters_len = counters.len();
    };

    if counters_len > 0 {
        let msg = format!("{counters_len} counters are active");
        ctx.say(msg).await?;
    } else {
        ctx.say("No counters active").await?;
    }

    Ok(())
}
