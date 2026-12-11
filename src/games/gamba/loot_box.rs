use std::fmt::Display;

use super::*;

impl LootBox {
    pub fn from_weighted_rarity(weighted_rarity: WeightedRarity) -> Self {
        Self {
            weighted_rarity
        }
    }

    pub fn generate_loot_pool(rarity_set: &Vec<WeightedRarity>) -> Vec<Arc<LootBox>> {
        let pool_size = GAMBA_LOOT_POOL_SIZE;

        (0..pool_size)
            .into_iter()
            .map(|_| Arc::new(Self::generate(rarity_set)))
            .collect()
    }

    pub fn generate(rarity_set: &Vec<WeightedRarity>) -> Self {
        Self {
            weighted_rarity: WeightedRarity::generate(rarity_set)
        }
    }

    pub fn get_rarity(&self) -> Rarity {
        self.weighted_rarity.rarity()
    }

    pub fn get_weight(&self) -> u16 {
        self.weighted_rarity.get_weight()
    }
}

impl Display for LootBox {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        use Rarity::*;
        
        let s = match self.get_rarity() {
            Legendary => "🔱",
            Epic => "♋",
            UltraRare => "🈴",
            SuperRare => "🈸",
            Rare => "🈁",
            Common => "◽",
            NoRarity => "⬛"
        };

        f.write_str(s)
    }
}
