use crate::{data::{BotError, Context}, util::context::get_context_data};

#[poise::command(prefix_command)]
pub async fn bullshite(ctx: Context<'_>) -> Result<(), BotError> {
    let (_, _, _) = get_context_data(&ctx).await?;

    let bullshite = rand::random_bool(0.5);

    let msg = match bullshite {
        true => "# AHHHHHHHHHHHHHHHHHHHHHHH!!!!!!!!!",
        false => "...🔫 do YOU have a bullshite?"
    };

    ctx.say(msg).await?;

    Ok(())
}
