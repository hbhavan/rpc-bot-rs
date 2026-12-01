use serde::Deserialize;

use crate::services::pokemon_api::{Named, PokeApiUrl};


#[derive(Clone, Deserialize)]
pub struct Abilities {
    pub is_hidden: bool,
    pub slot: u8,
    pub ability: Named
}
