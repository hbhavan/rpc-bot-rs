use std::fmt::Display;

use crate::games::MAX_RARITY_VALUE;

use super::*;

impl LootBox {
    pub fn generate_loot_pool() -> Vec<Arc<LootBox>> {
        let pool_size = GAMBA_LOOT_POOL_SIZE;

        (0..pool_size)
            .into_iter()
            .map(|_| Arc::new(LootBox {
                rarity: Rarity::from_u16(rand::random_range(0..MAX_RARITY_VALUE))
            }))
            .collect()
    }

    pub fn get_rarity(&self) -> Rarity {
        self.rarity
    }
}

impl Display for LootBox {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        use Rarity::*;
        
        let s = match self.rarity {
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
