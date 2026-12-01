use crate::data::{GameData, GameState, TickAdvance};

pub const MESSAGE_UPDATE_FREQUENCY: u64 = 2;

#[allow(dead_code)]
pub struct LogTick;

impl<D: GameData, S: GameState> TickAdvance<D, S> for LogTick {
    fn frequency(&self) -> u64 {
        1
    }

    fn on_tick(&mut self,
        _: &D,
        _: &mut S,
        tick: &u64)
    {
        println!("{}", tick);
    }
}
