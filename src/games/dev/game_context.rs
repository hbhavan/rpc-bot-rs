use poise::CreateReply;
use serenity::model::user::User;
use tokio::sync::watch;

use crate::{data::{BotError, Game, GameMessage, TickAdvance}, games::dev::events::*};

use super::*;

impl DevGame {
    pub fn create_bot_game(
        ctx: Context<'_>,
        message_id: MessageId,
        channel_id: ChannelId
    ) -> BotGame<DevGameData, DevGameState> {
        BotGame::<DevGameData, DevGameState>::init::<DevGame, String>(
            ctx,
            channel_id,
            message_id)
    }
}

impl DevGameState {
    pub fn count(&self) -> u8 {
        self.0.count
    }
}

impl Game<DevGameData, DevGameState, String> for DevGame {
    fn get_events(tx: watch::Sender<String>) -> Vec<Box<dyn TickAdvance<DevGameData, DevGameState>>> {
        vec![
            Box::new(LogTick),
            Box::new(IncrementCount),
            Box::new(UpdateMessage(tx))
        ]
    }

    fn game_type() -> crate::data::GameType {
        crate::data::GameType::Persistent
    }

    fn initialize(game_data: &DevGameData) -> DevGameState {
        DevGameState(Counter { count: game_data.0 })
    }

    fn handle_button_press(
        _: &DevGameData, 
        _: &mut DevGameState, 
        _: &User,
        _: &str
    ) -> Result<(), BotError> {
        Ok(())
    }
}

impl Default for Counter {
    fn default() -> Self {
        Self { count: 0 }
    }
}

impl GameData for DevGameData { }

impl GameState for DevGameState { }

impl GameMessage for String {
    fn new() -> Self {
        String::new()
    }

    fn reply(&self) -> CreateReply {
        CreateReply::new().content(self)
    }
}
