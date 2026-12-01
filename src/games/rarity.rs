use std::{cmp::Ordering, fmt::Display};

pub const MAX_RARITY_VALUE: u16 = 2016;

#[derive(Clone, Copy, PartialEq)]
pub enum Rarity {
    Common,
    Rare,
    SuperRare,
    UltraRare,
    Epic,
    Legendary,
    NoRarity
}

impl Rarity {
    pub fn get_weight(&self) -> u16 {
        use Rarity::*;

        // y = 5 ^ ((x ^ 1.6 - x) / x ^ 0.5)
        match self {
            Common => MAX_RARITY_VALUE,
            Rare => 348,
            SuperRare => 65,
            UltraRare => 13,
            Epic => 3,
            Legendary => 1,
            NoRarity => 0
        }
    }

    pub fn get_value(&self) -> u16 {
        match self {
            Rarity::NoRarity => 0,
            r => Rarity::Common.get_weight() / r.get_weight()
        }
    }

    pub fn from_u16(value: u16) -> Rarity {
        Self::rarities()
            .iter()
            .filter(|r| r.get_weight() > value)
            .last()
            .unwrap_or(&Rarity::NoRarity)
            .clone()
    }

    pub fn rarities() -> Vec<Rarity> {
        use Rarity::*;

        vec![
            Common,
            Rare,
            SuperRare,
            UltraRare,
            Epic,
            Legendary,
        ]
    }
}

impl Ord for Rarity {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.get_weight().cmp(&other.get_weight())
    }
}

impl PartialOrd for Rarity {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        self.get_weight().partial_cmp(&other.get_weight())
    }
}

impl Eq for Rarity { }

impl Display for Rarity {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        use Rarity::*;

        let s = match self {
            Common => "Common",
            Rare => "Rare",
            SuperRare => "Super Rare",
            UltraRare => "Ultra Rare",
            Epic => "Epic",
            Legendary => "Legendary",
            NoRarity => ""
        };

        f.write_str(s)
    }
}
