use std::{cmp::Ordering, fmt::Display};

pub const MAX_RARITY_VALUE: u16 = 9761;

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

        // y = 5 ^ ((x ^ 1.6 - 0.6x) / x ^ 0.5)
        match self {
            Common => MAX_RARITY_VALUE,
            Rare => 1470,
            SuperRare => 235,
            UltraRare => 41,
            Epic => 8,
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

    pub fn get_odds() -> Vec<f64> {
        Self::get_odds_rec(0, Self::get_weights(), &mut vec![])
    }

    fn get_odds_rec(curr: u16, rest: Vec<u16>, acc: &mut Vec<f64>) -> Vec<f64> {
        match rest.as_slice() {
            [x, rest @ ..] => {
                let delta = x - curr;
                let percent = (delta as f64 / MAX_RARITY_VALUE as f64) * 100.;

                acc.push(percent);

                Self::get_odds_rec(*x, rest.to_vec(), acc)
            }
            _ => acc.to_vec()
        }
    }

    pub fn get_weights() -> Vec<u16> {
        vec![1, 2, 3, 4, 5, 6]
            .iter()
            .map(|x: &u16| Self::calc(*x))
            .collect()
    }

    fn calc(val: u16) -> u16 {
        if val == 0 {
            return 0;
        }

        let x = val as f64;

        f64::floor(f64::powf(5., (f64::powf(x, 1.6) - 0.6 * x) / f64::powf(x, 0.5))) as u16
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

        let odds = self.get_value();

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
