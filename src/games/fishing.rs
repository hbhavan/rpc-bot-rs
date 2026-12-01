use std::{collections::HashMap, time::Instant};

use serenity::model::id::*;
use uuid::Uuid;

use crate::games::rarity::Rarity;

pub const CAST_LURE: &str = "cast_lure";
pub const UP_LURE: &str = "up_lure";
pub const DN_LURE: &str = "dn_lure";
pub const REEL_LURE: &str = "reel_lure";

pub struct Fishing; 

#[derive(Clone)]
pub struct FishingData {
    width: usize,
    height: usize,
}

pub struct FishingState {
    players: HashMap<UserId, Player>,
    fish: HashMap<FishId, Fish>,
    weather: Weather,
}

struct Player {
    color: PlayerColor,
    name: String,
    player_state: PlayerState,
    position: usize,
    score: i64,
}

#[derive(Clone)]
enum PlayerState {
    Cast(usize),
    Cooldown(u64),
    Idle,
    Absent(u64),
}

#[derive(Clone, PartialEq)]
pub enum PlayerColor {
    BrownCircle,
    BrownHeart,
    BrownSquare,
    GreenCircle,
    GreenHeart,
    GreenSquare,
    OrangeCircle,
    OrangeHeart,
    OrangeSquare,
    PinkHeart,
    PurpleCircle,
    PurpleHeart,
    PurpleSquare,
    RedCircle,
    RedHeart,
    RedSquare,
    WhiteCircle,
    WhiteHeart,
    WhiteSquare,
    YellowCircle,
    YellowHeart,
    YellowSquare,
    Default
}

#[derive(Clone, Copy, Eq, Hash, PartialEq)]
pub struct FishId(Uuid);

#[derive(Clone, Copy, PartialEq)]
struct Fish {
    fish_id: FishId,
    fish_type: FishType,
    position: (usize, usize),
    direction: Direction,
    rarity: Rarity
}

#[derive(Clone, Copy, PartialEq)]
enum FishType {
    Normal,
    Shark,
    Squid,
    Tropical
}

#[derive(Clone, Copy, PartialEq)]
enum Direction {
    Left,
    Right
}

#[derive(Clone)]
enum Tile {
    Air,
    Fish(FishType),
    Player(UserId, PlayerColor),
    Line,
    Lure(UserId),
    LureWithFish(UserId, FishType),
    Water,
    Weather(Weather)
}

#[derive(Clone)]
enum Weather {
    Normal,
    Rain,
    Sun,
    Wind(u8)
}

mod events;
mod fish;
mod game_context;
pub mod modal;
mod player;
mod tile;
mod weather;

use events::*;
use fish::*;
use game_context::*;
pub use modal::*;
use player::*;
use tile::*;
use weather::*;
