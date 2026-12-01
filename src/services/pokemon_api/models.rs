pub type PokemonId = u16;

#[derive(Clone, Deserialize)]
pub struct Named {
    pub name: String,
    pub url: PokeApiUrl
}

pub mod ability;
pub mod pokemon;

pub use ability::*;
pub use pokemon::*;
use serde::Deserialize;

use crate::services::pokemon_api::PokeApiUrl;
