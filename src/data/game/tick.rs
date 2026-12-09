use std::sync::Arc;

use crate::data::{GameData, GameState, TickAdvance, observer::{Notification, Observer}};

pub const MESSAGE_UPDATE_FREQUENCY: u64 = 2;

#[allow(dead_code)]
pub struct LogTick(pub Arc<Observer>);

impl<D: GameData, S: GameState> TickAdvance<D, S> for LogTick {
    fn frequency(&self) -> u64 {
        1
    }

    fn on_tick(&mut self,
        _: &D,
        _: &mut S,
        tick: &u64)
    {
        self.0.emit(Notification::Log(format!("{}", tick)));
    }
}
