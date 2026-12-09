use std::sync::Arc;

use serenity::model::id::UserId;

use crate::{data::{BotGame, observer::{Notification, Observer}}, games::*};

pub struct BotState {
    pub fishing: BotGame<Fishing, FishingData, FishingState>,
    pub gamba: BotGame<Gamba, GambaData, GambaState>,

    observer: Arc<Observer>,

    bot_id: Option<UserId>
}


impl BotState {
    pub fn new(
        bot_id: Option<UserId>,
        observer: Arc<Observer>
    ) -> Self {
        Self {
            fishing: BotGame::<Fishing, FishingData, FishingState>::new(observer.clone()),
            gamba: BotGame::<Gamba, GambaData, GambaState>::new(observer.clone()),

            observer,
            bot_id
        }
    }

    pub fn fishing(&self) -> &BotGame<Fishing, FishingData, FishingState> {
        &self.fishing
    }

    pub fn gamba(&self) -> &BotGame<Gamba, GambaData, GambaState> {
        &self.gamba
    }

    pub fn observer(&self) -> Arc<Observer> {
        self.observer.clone()
    }

    pub fn bot_id(&self) -> Option<UserId> {
        self.bot_id
    }
}
