use rand::random_range;

use crate::{data::{BotError, Context}, services::pokemon_api::{self, request::pokemon::{get_pokemon_count, get_pokemon_species}}, util::{StringExtensions, VecExtensions, context::get_context_data}};

/// Draw a random Pokemon from memory
///
/// This command queries the PokeApi Pokemon-Species endpoint and can return
/// alternate forms if they exist.
#[poise::command(slash_command)] 
pub async fn pokedraw(ctx: Context<'_>) -> Result<(), BotError> {
    let (_, _, user) = get_context_data(&ctx).await?;

    let observer = ctx.data().observer();

    let pokemon_count = get_pokemon_count().await?;

    let pokemon_id = random_range(1..pokemon_count);

    let (id, pokemon) = get_pokemon_species(pokemon_id as u16).await
        .map(|p| p.varieties
            .get_rand()
            .map(|v| (pokemon_id, v.pokemon.name.clone()))
            .unwrap_or((pokemon_id, p.name)))
        .map_err(|e| observer.log(format!("Error getting pokemon - {}", e).as_str()))
        .unwrap_or((0, pokemon_api::models::Pokemon::missing_no().name));

    let msg = format!("{} will draw:\n# {} - {}", user, id, pokemon.capitalize());

    ctx.say(msg).await?;

    Ok(())
}

#[poise::command(slash_command)] 
pub async fn get_pokemon_species_by_id(ctx: Context<'_>, pokemon_id: u16) -> Result<(), BotError> {
    ctx.defer().await?;

    let pokemon = get_pokemon_species(pokemon_id).await?;

    let msg = format!("Pokemon {} is {}", pokemon_id, pokemon.name.capitalize());

    ctx.say(msg).await?;

    Ok(())
}
