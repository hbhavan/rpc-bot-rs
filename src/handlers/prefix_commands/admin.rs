use crate::{constants::{CANNOT_GET_GUILD_ID, GAMBA_ERR_NOT_RUNNING}, data::{BotError, Context}, games::{LootBox, game_context}};


#[poise::command(
    slash_command,
    hide_in_help,
    owners_only)]
pub async fn reset_loot_pool(ctx: Context<'_>) -> Result<(), BotError> {
    let guild_id = ctx
        .guild_id()
        .ok_or(CANNOT_GET_GUILD_ID)?;

    let _ = {
        let gamba = ctx
            .data()
            .gamba();

        let gamba_games = gamba
            .games();

        let gamba_game = gamba_games
            .get(&guild_id)
            .ok_or(GAMBA_ERR_NOT_RUNNING)?.game_context.clone();

        let mut gamba_context = gamba_game.lock().unwrap();

        let loot_pool = LootBox::generate_loot_pool();

        gamba_context.game_state.loot_pool = loot_pool;
    };

    ctx.say("Loot pool refreshed").await?;

    Ok(())
}
