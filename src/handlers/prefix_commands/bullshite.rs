use crate::data::{BotError, Context};

#[poise::command(prefix_command)]
pub async fn bullshite(ctx: Context<'_>) -> Result<(), BotError> {
    ctx.defer().await?;

    let bullshite = rand::random_bool(0.5);

    let msg = match bullshite {
        true => "# AHHHHHHHHHHHHHHHHHHHHHHH!!!!!!!!!",
        false => "...🔫 do YOU have a bullshite?"
    };

    ctx.say(msg).await?;

    Ok(())
}
