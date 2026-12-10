use crate::{constants::GAMBA_ERR_NOT_RUNNING, data::{BotError, Context}, games::{LootBox, Rarity}, util::context::get_context_data};

#[poise::command(
    slash_command,
    hide_in_help,
    owners_only)]
pub async fn reset_loot_pool(ctx: Context<'_>) -> Result<(), BotError> {
    let (guild_id, _, _) = get_context_data(&ctx).await?;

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

#[poise::command(
    slash_command,
    hide_in_help,
    owners_only)]
pub async fn get_odds(ctx: Context<'_>) -> Result<(), BotError> {
    let (_, _, _) = get_context_data(&ctx).await?;

    let weights = Rarity::get_weights();

    let odds = Rarity::get_odds();

    let total: f64 = odds.iter().sum();

    let weights_str: String = weights
        .iter()
        .map(|x| format!("{}\n", x))
        .collect();

    let odds_str: String = odds
        .iter()
        .map(|x| format!("{}\n", x))
        .collect();

    let msg = format!("# WEIGHTS:\n```\n{}```\n# ODDS:\n```\n{}```\n# TOTAL:\n```{}```", weights_str, odds_str, total);

    ctx.say(msg).await?;

    Ok(())
}
