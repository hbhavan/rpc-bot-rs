use std::{collections::{HashMap, HashSet}, sync::{Arc, Mutex}, time::{Duration, Instant}};
use serenity::model::id::UserId;
use crate::{constants::{GAMBA_LOOT_POOL_SIZE, GAMBA_PULL_SIZE, GAMBA_DURATION_SECONDS}, data::{GameData, GameState}, games::Rarity};

pub struct Gamba {
    daily_refresh_timestamp: Arc<Mutex<Instant>>,
    loot_pool_refresh_timestamp: Arc<Mutex<Instant>>
}

#[derive(Clone)]
pub struct GambaData {
    loot_pool_size: usize,
    gamba_pull_size: usize,
    gamba_timespan: Duration
}

impl GameData for GambaData {

}

impl Default for GambaData {
    fn default() -> Self {
        Self {
            loot_pool_size: GAMBA_LOOT_POOL_SIZE,
            gamba_pull_size: GAMBA_PULL_SIZE,
            gamba_timespan: Duration::from_secs(GAMBA_DURATION_SECONDS)
        }
    }
}

pub struct GambaState {
    gamba_mode: GambaMode,
    pub loot_pool: Vec<Arc<LootBox>>,
    claims: HashSet<UserId>,
    pulls: HashSet<UserId>,
    dailies: HashSet<UserId>,
    last_daily_reset_update: Instant,
    last_loot_pool_update: Instant,
}

impl GameState for GambaState { }

impl Default for GambaState {
    fn default() -> Self {
        Self {
            gamba_mode: GambaMode::Idle,
            loot_pool: LootBox::generate_loot_pool(),
            claims: HashSet::new(),
            pulls: HashSet::new(),
            dailies: HashSet::new(),
            last_daily_reset_update: Instant::now(),
            last_loot_pool_update: Instant::now(),
        }
    }
}

enum GambaMode {
    Active { 
        gamba_rolls: HashMap<Reaction, Arc<LootBox>>,
        winners: HashMap<UserId, (String, Reaction, Arc<LootBox>)>
    },
    Idle
}

impl Default for GambaMode {
    fn default() -> Self {
        GambaMode::Idle
    }
}

#[derive(Clone, Eq, Hash, PartialEq)]
pub enum Reaction {
    A,
    B,
    C,
    D,
    E,
    F,
    G,
    H,
    I,
    J,
    K,
    L
}

#[derive(Clone)]
pub struct LootBox {
    rarity: Rarity
}

pub mod events;
pub mod game_context;
pub mod loot_box;
pub mod reactions;

pub use events::*;
pub use game_context::*;
pub use loot_box::*;
pub use reactions::*;

