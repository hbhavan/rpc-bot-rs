pub type PokemonId = u16;

#[derive(Clone, Default, Deserialize)]
pub struct Named {
    pub name: String,
    pub url: PokeApiUrl
}

pub mod ability;
pub mod pokemon;
pub mod generation;

//pub use ability::*;
pub use pokemon::*;
pub use generation::*;
use serde::Deserialize;

use crate::services::pokemon_api::PokeApiUrl;
