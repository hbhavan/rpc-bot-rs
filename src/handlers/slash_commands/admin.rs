use crate::{constants::GAMBA_ERR_NOT_RUNNING, data::{BotError, Context}, games::{LootBox, Rarity, WeightedRarity}, handlers::slash_commands::gamba::GambaInfoOption, util::context::get_context_data};

#[poise::command(
    slash_command,
    hide_in_help,
    owners_only)]
pub async fn reset_loot_pool(ctx: Context<'_>) -> Result<(), BotError> {
    let (guild_id, _, _) = get_context_data(&ctx).await?;

    let loot_pool = {
        let rarity_set = ctx
            .data()
            .rarity_set();

        let gamba = ctx
            .data()
            .gamba();

        let gamba_games = gamba
            .games();

        let gamba_game = gamba_games
            .get(&guild_id)
            .ok_or(GAMBA_ERR_NOT_RUNNING)?.game_context.clone();

        let mut gamba_context = gamba_game.lock().unwrap();

        let loot_pool = LootBox::generate_loot_pool(rarity_set);

        gamba_context.game_state.loot_pool = loot_pool;

        gamba_context.game_state.get_info(
            GambaInfoOption::LootPool,
            &gamba.game(),
            rarity_set)
    };

    let msg = format!("Loot pool refreshed:\n{}", loot_pool);
    ctx.say(msg).await?;

    Ok(())
}
