pub const FISHING_EVENTS_FISH_SPAWN_FREQUENCY: u64 = 10;
pub const FISHING_EVENTS_FISH_MOVE_FREQUENCY: u64 = 5;
pub const FISHING_EVENTS_TICK_DURATION: u64 = 600;

pub const FISHING_REFRESH_THRESHHOLD: u64 = 600;

pub const FISHING_AIR_HEIGHT: usize = 3;
pub const FISHING_COOLDOWN_LENGTH: u64 = 60;
pub const FISHING_GAME_WIDTH: usize = 16;
pub const FISHING_GAME_HEIGHT: usize = FISHING_AIR_HEIGHT + FISHING_WATER_HEIGHT;
pub const FISHING_MAX_PLAYER_COUNT: usize = FISHING_GAME_WIDTH - 2 * FISHING_PLAYER_OFFSET;
pub const FISHING_PLAYER_OFFSET: usize = 2;
pub const FISHING_WATER_HEIGHT: usize = 8;

pub const FISHING_ERR_ALREADY_RUNNING: &str = "There is already a fishing game happening. Type `/join_fishing` to join.";
