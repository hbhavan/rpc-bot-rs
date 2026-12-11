use std::{collections::{HashSet}, fmt::{Debug, Display}, sync::Arc};

use serenity::model::id::UserId;

use crate::{data::{BotGame, observer::Observer}, games::*};

pub struct BotState {
    fishing: BotGame<Fishing, FishingData, FishingState>,
    gamba: BotGame<Gamba, GambaData, GambaState>,

    bot_context: Arc<BotContext>,

    bot_id: Option<UserId>
}

pub struct BotContext {
    rarity_set: Vec<WeightedRarity>,
    observer: Arc<Observer>
}

impl BotState {
    pub fn new(
        bot_id: Option<UserId>,
        observer: Arc<Observer>
    ) -> Self {
        let rarity_set = WeightedRarity::get_rarity_set();

        let bot_ctx = BotContext {
            rarity_set,
            observer
        };

        let bot_context = Arc::new(bot_ctx);

        Self {
            fishing: BotGame::<Fishing, FishingData, FishingState>::new(bot_context.clone()),
            gamba: BotGame::<Gamba, GambaData, GambaState>::new(bot_context.clone()),

            bot_context,
            bot_id
        }
    }

    pub fn fishing(&self) -> &BotGame<Fishing, FishingData, FishingState> {
        &self.fishing
    }

    pub fn gamba(&self) -> &BotGame<Gamba, GambaData, GambaState> {
        &self.gamba
    }

    pub fn bot_context(&self) -> Arc<BotContext> {
        self.bot_context.clone()
    }

    pub fn rarity_set(&self) -> &Vec<WeightedRarity> {
        &self.bot_context.rarity_set
    }

    pub fn observer(&self) -> Arc<Observer> {
        self.bot_context.observer()
    }

    pub fn bot_id(&self) -> Option<UserId> {
        self.bot_id
    }
}

impl BotContext {
    pub fn rarity_set(&self) -> &Vec<WeightedRarity> {
        &self.rarity_set
    }

    pub fn observer(&self) -> Arc<Observer> {
        self.observer.clone()
    }

}

impl Display for BotState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Bot State")
    }
}


impl Debug for BotState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let bot_id = self.bot_id
            .map(|b| b.to_string())
            .unwrap_or(String::from("Not Set"));

        let fishing_games = self.fishing
            .games()
            .len();
        let gamba_games = self.gamba
            .games()
            .len();

        let s = format!("Bot Id: {}
            Fishing games: {}\n
            Gamba games: {}\n",
            bot_id, fishing_games, gamba_games);

        f.write_str(&s)
    }
}
