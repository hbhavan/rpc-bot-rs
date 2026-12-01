use crate::data::{BotError, BotState};

pub type Context<'a> = poise::Context<'a, BotState, BotError>;
pub type AppContext<'a> = poise::ApplicationContext<'a, BotState, BotError>;

