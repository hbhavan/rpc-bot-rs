use serenity::model::id::{ChannelId, MessageId};

use crate::data::{BotGame, Context, GameData, GameState};

pub struct DevGame;

struct Counter { pub count: u8 }
#[derive(Default)]
pub struct DevGameData(pub u8);
#[derive(Default)]
pub struct DevGameState(Counter);

mod events;
mod game_context;
