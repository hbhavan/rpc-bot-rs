use std::{collections::HashMap, sync::{Arc, Mutex}, time::{Duration, Instant}};
use poise::CreateReply;
use serenity::model::{id::GuildId, user::User};
use tokio::{sync::watch::Sender, task::JoinHandle, time::interval};
use crate::{constants::{BOT_EVENTS_EVERY_TICK, BOT_EVENTS_MINUTE, BOT_EVENTS_START_IMMEDIATELY}, data::{BotError, observer::{self, Observer}}};

pub trait Game<D: GameData, S: GameState> {
    fn new(observer: Arc<Observer>) -> Self;

    fn initialize_state(&self, game_data: &D) -> S;

    fn get_events(tx: Sender<CreateReply>, observer: Arc<Observer>) -> Vec<Box<dyn TickAdvance<D, S>>>;

    fn game_type() -> GameType;

    fn update_frequency() -> u64 { MESSAGE_UPDATE_FREQUENCY }

    fn tick_duration() -> u64 { BOT_EVENTS_MINUTE }

    fn handle_button_press(
        _game_data: &D,
        _game_state: &mut S,
        _user: &User,
        _button_id: &str
    ) -> Result<(), BotError> {
        Ok(()) 
    }

    fn game_over(game_context: &mut GameContext<D, S>) -> CreateReply {
        game_context.game_over_msg()
    }
}

pub trait GameData: Default + Send + Sync { }

pub trait GameState: Default + Send + Sync { }

pub struct BotGame<G: Game<D, S>, D: GameData, S: GameState> {
    game: G,
    games: Arc<Mutex<HashMap<GuildId, GameInstance<D, S>>>>,
}

pub struct GameInstance<D: GameData, S: GameState> {
    pub game_context: Arc<Mutex<GameContext<D, S>>>,
    game_receiver: Option<JoinHandle<()>>,
    game_loop: Option<JoinHandle<()>>,
    sender: Sender<CreateReply>,
}

pub struct GameContext<D: GameData, S: GameState> {
    pub game_state: S,
    pub last_updated: Instant,
    game_data: D,
}

pub enum GameType {
    Refreshed(u64),
    Temporary(Duration)
}

pub trait TickAdvance<D: GameData, S: GameState>: Send + Sync {
    fn frequency(&self) -> u64;

    fn on_tick(&mut self,
        game_data: &D,
        game_state: &mut S,
        tick: &u64);
}

pub mod bot_game;
pub mod tick;

pub use bot_game::*;
pub use tick::*;

