use poise::CreateReply;
use serenity::builder::EditMessage;
use tokio::sync::watch::Sender;

use crate::{constants::GAMBA_LOOT_POOL_DURATION_SECONDS, data::TickAdvance, games::{GambaData, GambaState, gamba::GambaMode}};

pub struct HandleGamba(pub Sender<CreateReply>);

impl TickAdvance<GambaData, GambaState> for HandleGamba {
    fn frequency(&self) -> u64 {
        1
    }

    fn on_tick(&mut self,
        _game_data: &GambaData,
        game_state: &mut GambaState,
        tick: &u64
    ) {
        let time_left = GAMBA_LOOT_POOL_DURATION_SECONDS - tick;

        self.0.send_replace(CreateReply::default()
            .content(format!("Time left: {}", time_left)));
    }
}
