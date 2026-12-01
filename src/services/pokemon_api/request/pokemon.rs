use serde::{Serialize, de::DeserializeOwned};
use serenity::FutureExt;

use crate::{data::BotError, services::pokemon_api::{Named, Pokemon, pokeapi_first, pokeapi_get, pokeapi_list}};

const POKEMON: &str = "pokemon";
const POKEMON_COLORS: &str = "pokemon-color";
const POKEMON_FORM: &str = "pokemon-form";
const POKEMON_SPECIES: &str = "pokemon-species";

pub async fn get_pokemon_count() -> Result<usize, BotError> {
    pokeapi_first::<Named>(POKEMON_SPECIES).await
        .map(|r| r.count())
}

pub async fn get_pokemon_species(id: u16) -> Result<Pokemon, BotError> {
    pokeapi_get(POKEMON_SPECIES, id).await
}

pub async fn get_varieties(id: u16) -> Result<Vec<Named>, BotError> {
    get_pokemon_species(id).await
        .map(|r| r.varieties
            .iter()
            .map(|v| v.pokemon.clone())
            .collect())
}
