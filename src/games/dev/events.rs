use tokio::sync::watch::Sender;

use super::*;
use crate::{constants::{BOT_EVENTS_EVERY_TICK}, data::TickAdvance};

pub struct IncrementCount;
pub struct LogTick;
pub struct UpdateMessage(pub Sender<String>);

impl TickAdvance<DevGameData, DevGameState> for IncrementCount {
    fn frequency(&self) -> u64 { BOT_EVENTS_EVERY_TICK }

    fn on_tick(&mut self,
        _game_data: &DevGameData,
        game_state: &mut DevGameState,
        _sub_tick: &u64)
    {
        game_state.0.count = game_state.0.count + 1
    }
}

impl TickAdvance<DevGameData, DevGameState> for LogTick {
    fn frequency(&self) -> u64 { BOT_EVENTS_EVERY_TICK }

    fn on_tick(&mut self,
        _: &DevGameData,
        _: &mut DevGameState,
        sub_tick: &u64)
    {
        println!("Ticking {}", sub_tick);
    }
}


impl TickAdvance<DevGameData, DevGameState> for UpdateMessage {
    fn frequency(&self) -> u64 {
        4
    }

    fn on_tick(&mut self,
        _game_data: &DevGameData,
        _game_state: &mut DevGameState,
        sub_tick: &u64
    ) {
        self.0.send_replace(format!("Hello: {sub_tick}"));
    }
}
