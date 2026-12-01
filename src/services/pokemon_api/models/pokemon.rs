use serde::Deserialize;

use crate::services::pokemon_api::Named;

#[derive(Clone, Default, Deserialize)]
pub struct Pokemon {
    pub id: u16,
    pub is_baby: bool,
    pub is_legendary: bool,
    pub is_mythical: bool,
    pub name: String,
    pub order: u16,
    pub varieties: Vec<PokemonVarity>
}

#[derive(Clone, Deserialize)]
pub struct PokemonVarity {
    pub is_default: bool,
    pub pokemon: Named
}


impl Pokemon {
    pub fn missing_no() -> Self {
        Self {
            id: 0,
            name: "missingno.".into(),
            order: 0,
            ..Default::default()
        }
    }
}
