use crate::{data::{BotGame}, games::*};

pub struct BotState {
    pub fishing: BotGame<Fishing, FishingData, FishingState>,
    pub gamba: BotGame<Gamba, GambaData, GambaState>,
}


impl BotState {
    pub fn new() -> Self {
        Self {
            fishing: BotGame::<Fishing, FishingData, FishingState>::new(),
            gamba: BotGame::<Gamba, GambaData, GambaState>::new()
        }
    }

    pub fn fishing(&self) -> &BotGame<Fishing, FishingData, FishingState> {
        &self.fishing
    }

    pub fn gamba(&self) -> &BotGame<Gamba, GambaData, GambaState> {
        &self.gamba
    }
}
