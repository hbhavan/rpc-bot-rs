use crate::{data::BotError, services::pokemon_api::{Generation, Region, pokeapi_get}};

const GENERATION: &str = "generation";

pub async fn get_generation_by_region(region: Region) -> Result<Generation, BotError> {
    let id = region.get_generation() as u16;

    pokeapi_get(GENERATION, id).await
}
