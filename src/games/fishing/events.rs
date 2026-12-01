use poise::CreateReply;
use serenity::builder::{CreateActionRow, CreateButton};
use serenity::model::application::ButtonStyle;
use tokio::sync::watch::Sender;

use crate::constants::{BOT_EVENTS_EVERY_TICK, FISHING_EVENTS_FISH_MOVE_FREQUENCY, FISHING_EVENTS_FISH_SPAWN_FREQUENCY, FISHING_WATER_HEIGHT};
use crate::data::{Game, TickAdvance};

use super::*;

pub struct SpawnFish;
pub struct MoveFish;
pub struct DecrementCooldowns;
pub struct RenderPond(pub Sender<CreateReply>);

impl TickAdvance<FishingData, FishingState> for SpawnFish {
    fn frequency(&self) -> u64 {
        Fishing::tick_duration() / FISHING_EVENTS_FISH_SPAWN_FREQUENCY
    }

    fn on_tick(&mut self,
        game_data: &FishingData,
        game_state: &mut FishingState,
        _: &u64)
    {
        let (x, direction) = match rand::random_bool(0.5) {
            true => (0, Direction::Right),
            false => (game_data.width, Direction::Left),
        };
        let y: usize = rand::random_range(0..FISHING_WATER_HEIGHT);

        let fish_id = FishId(Uuid::new_v4());

        let fish = Fish {
            fish_id,
            fish_type: FishType::Normal,
            position:(x, y),
            direction,
            rarity: Rarity::Common
        };

        game_state.fish.insert(fish_id, fish);
    }
}


impl TickAdvance<FishingData, FishingState> for MoveFish {
    fn frequency(&self) -> u64 {
        FISHING_EVENTS_FISH_MOVE_FREQUENCY
    }

    fn on_tick(&mut self,
        game_data: &FishingData,
        game_state: &mut FishingState,
        _: &u64
    ) {
        let new_positions: Vec<(FishId, Option<(usize, usize)>)> = game_state.fish
            .iter()
            .map(|f| (f.0.clone(), f.1.move_fish(game_data.width)))
            .collect();

        for (fish_id, pos) in new_positions {
            if let Some(p) = pos && 
                let Some(fish) = game_state.fish.get_mut(&fish_id) {
                fish.position = p
            } else {
                let _ = game_state.remove_fish(&fish_id);
            }
        }
    }
}

impl TickAdvance<FishingData, FishingState> for RenderPond {
    fn frequency(&self) -> u64 {
        BOT_EVENTS_EVERY_TICK
    }

    fn on_tick(&mut self,
        game_data: &FishingData,
        game_state: &mut FishingState,
        _: &u64
    ) {
        let pond = game_state.render_pond(game_data);

        let reply = poise::CreateReply::default()
            .content(format!("{pond}\n(type `/join_fishing` to join)"))
            .components(vec![
                CreateActionRow::Buttons(vec![
                    CreateButton::new(CAST_LURE)
                        .label("Cast lure")
                        .style(ButtonStyle::Primary),
                    CreateButton::new(UP_LURE)
                        .label("Raise")
                        .style(ButtonStyle::Secondary),
                    CreateButton::new(DN_LURE)
                        .label("Lower")
                        .style(ButtonStyle::Secondary),
                    CreateButton::new(REEL_LURE)
                        .label("Reel")
                        .style(ButtonStyle::Success)
                ])
            ]);

        self.0.send_replace(reply);
    }
}

impl TickAdvance<FishingData, FishingState> for DecrementCooldowns {
    fn frequency(&self) -> u64 {
        BOT_EVENTS_EVERY_TICK
    }

    fn on_tick(&mut self,
        _game_data: &FishingData,
        game_state: &mut FishingState,
        _tick: &u64)
    {
        for player in game_state.players.iter_mut() {
            player.1.player_state = match player.1.player_state.clone() {
                PlayerState::Cooldown(0) => PlayerState::Idle,
                PlayerState::Cooldown(c) => PlayerState::Cooldown(c - 1),
                PlayerState::Absent(c) if c > 0 => PlayerState::Absent(c - 1),
                p => p
            }
        }
    }
}
