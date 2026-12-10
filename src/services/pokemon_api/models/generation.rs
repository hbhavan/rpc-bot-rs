use poise::ChoiceParameter;
use serde::Deserialize;

use crate::services::pokemon_api::Named;

#[derive(ChoiceParameter)]
pub enum Region {
    Kanto,
    Johto,
    Hoenn,
    Sinnoh,
    Unova,
    Kalos,
    Alola,
    Galar,
    Paldea,
}

#[derive(Clone, Default, Deserialize)]
pub struct Generation {
    pub id: u16,
    pub name: String,
    pub abilities: Vec<Named>,
    pub main_region: Named,
    pub moves: Vec<Named>,
    pub pokemon_species: Vec<Named>
}

impl Region {
    pub fn get_generation(&self) -> u8 {
        use Region::*;

        match self {
            Kanto => 1,
            Johto => 2,
            Hoenn => 3,
            Sinnoh => 4,
            Unova => 5,
            Kalos => 6,
            Alola => 7,
            Galar => 8,
            Paldea => 9,
        }
    }
}
