use std::{cmp::Ordering, fmt::Display};

const MAX_RARITY_WEIGHT: u16 = 9761;

#[derive(Clone, Copy, Hash, PartialEq)]
pub enum Rarity {
    Common,
    Rare,
    SuperRare,
    UltraRare,
    Epic,
    Legendary,
    NoRarity
}

#[derive(Clone, Copy, Hash, PartialEq)]
pub struct WeightedRarity {
    rarity: Rarity,
    weight: u16
}

impl Rarity {
    pub fn rarities() -> Vec<Rarity> {
        use Rarity::*;

        vec![
            Legendary,
            Epic,
            UltraRare,
            SuperRare,
            Rare,
            Common,
        ]
    }
}

impl WeightedRarity {
    pub fn generate(rarity_set: &Vec<WeightedRarity>) -> Self {
        let max_rarity_weight = rarity_set
            .last()
            .map(|r| r.weight)
            .unwrap_or(MAX_RARITY_WEIGHT);

        let rand = rand::random_range(0..max_rarity_weight);

        rarity_set
            .iter()
            .find(|r| r.weight > rand)
            .unwrap_or(&Self::no_rarity())
            .clone()
    }

    pub fn rarity(&self) -> Rarity {
        self.rarity.clone()
    }

    pub fn get_weight(&self) -> u16 {
        self.weight
    }

    pub fn get_rarity_set() -> Vec<WeightedRarity> {
        Rarity::rarities()
            .iter()
            .enumerate()
            .map(|(i, r)| WeightedRarity {
                rarity: r.clone(),
                weight: Self::calc((i + 1) as u16)
            })
            .collect()
    }

    pub fn get_odds(rarity_set: &Vec<WeightedRarity>) -> Vec<(Rarity, f64)> {
        let weights = rarity_set
            .iter()
            .map(|x| x.clone())
            .collect();

        Self::get_odds_rec(Self::no_rarity(), weights, &mut vec![])
    }

    fn get_odds_rec(
        curr: WeightedRarity,
        rest: Vec<WeightedRarity>,
        acc: &mut Vec<(Rarity, f64)>) -> Vec<(Rarity, f64)> {
        match rest.as_slice() {
            [x, rest @ ..] => {
                let max = rest
                    .last()
                    .unwrap_or(x);

                let delta = x.weight - curr.weight;
                let percent = (delta as f64 / max.weight as f64) * 100.;

                acc.push((x.rarity.clone(), percent));

                Self::get_odds_rec(*x, rest.to_vec(), acc)
            }
            _ => acc.to_vec()
        }
    }

    ///           (x ^ 1.6 - 0.5 x)
    /// y = 7.4 ^ (---------------)
    ///           (   x ^ 0.77    )
    fn calc(val: u16) -> u16 {
        if val == 0 {
            return 0;
        }

        let x = val as f64;

        f64::floor(f64::powf(7.4, (f64::powf(x, 1.6) - 0.5 * x) / f64::powf(x, 0.77))) as u16
    }

    fn no_rarity() -> Self {
        Self {
            rarity: Rarity::NoRarity,
            weight: 0
        }
    }

    pub fn describe_odds(rarity_set: &Vec<WeightedRarity>) -> String {
        let odds = WeightedRarity::get_odds(rarity_set);

        let odds_str: String = odds
            .iter()
            .map(|x| {
                format!("{:-<32}{:05.2}%\n", format!("{}", x.0), x.1)
            })
            .collect();

        let total: f64 = odds
            .iter()
            .map(|x| x.1)
            .sum();

        let msg = format!("# ODDS:\n```\n{}{:=<38}\n{:-<31}{:06.2}%```", odds_str, "", "TOTAL", total);

        msg
    }
}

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

impl Ord for WeightedRarity {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.get_weight().cmp(&other.get_weight())
    }
}

impl PartialOrd for WeightedRarity {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        self.get_weight().partial_cmp(&other.get_weight())
    }
}

impl Eq for WeightedRarity { }

impl Display for WeightedRarity {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&format!("{}", self.rarity))
    }
}
