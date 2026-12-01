use std::{fmt::Display};

use serenity::model::user::User;

use crate::{constants::*, data::BotError};

use super::*;

impl Player {
    pub fn from_user(user: &User, game_state: &FishingState) -> Result<Self, BotError> {
        if game_state.players.contains_key(&user.id) {
            return Err(format!("Player {} is already in the game", user.name).into())
        }

        if game_state.players.len() == FISHING_MAX_PLAYER_COUNT {
            return Err(format!("Player {} is already in the game", user.name).into())
        }

        let color = Self::get_new_player_color(game_state.used_colors());
        let position = Self::get_new_player_position(game_state.used_positions());

        Ok(Player {
            color: color,
            name: user.name.clone(),
            position: position,
            player_state: PlayerState::Idle,
            score: 0,
        })
    }

    pub fn handle_button_press(&self, button_id: &str) -> Result<PlayerState, BotError> {
            use PlayerState::*;

            match (button_id, &self.player_state) {
                (_, Cooldown(c)) => Err(format!("You are on cooldown for {} seconds.", c).into()),

                (UP_LURE, Cast(y)) if *y > 0 => Ok(Cast(y - 1)),
                (UP_LURE, Cast(y)) if *y == 0 => Err("Lure cannot go higher".into()),
                (UP_LURE, Idle) => Err("Cast your reel first".into()),

                (DN_LURE, Cast(y)) if *y < FISHING_WATER_HEIGHT - 1 => Ok(Cast(y + 1)),
                (DN_LURE, Cast(_)) => Err("Lure cannot go lower".into()),
                (DN_LURE, Idle) => Ok(Cast(0)),

                (CAST_LURE, Idle) => Ok(Cast(FISHING_WATER_HEIGHT / 2)),
                (CAST_LURE, _) => Err("Your lure is already cast".into()),

                (REEL_LURE, Cast(_)) => Ok(Cooldown(FISHING_COOLDOWN_LENGTH)),
                (REEL_LURE, _) => Err("Your lure must be cast".into()),

                (_, _) => Err("Unrecognized command".into())
            }
    }

    fn get_new_player_color(used_colors: Vec<PlayerColor>) -> PlayerColor {
        let available_colors = Self::available_colors(used_colors);

        let i = rand::random_range(0..available_colors.len());

        available_colors.iter().nth(i).unwrap_or(&PlayerColor::Default).clone()
    }

    fn available_colors(used_colors: Vec<PlayerColor>) -> Vec<PlayerColor> {
        let mut colors = vec![];

        for color in get_player_colors() {
            if !used_colors.contains(&color) {
                colors.push(color);
            }
        }

        colors
    }

    fn get_new_player_position(used_positions: Vec<usize>) -> usize {
        let available_positions = Self::available_positions(used_positions);

        let i = rand::random_range(2..available_positions.len());

        available_positions.iter().nth(i).expect("Trying to add too many players").clone()
    }

    fn available_positions(used_positions: Vec<usize>) -> Vec<usize> {
        let mut positions = vec![];

        for position in FISHING_PLAYER_OFFSET..(FISHING_GAME_WIDTH - FISHING_PLAYER_OFFSET) {
            if !used_positions.contains(&position) {
                positions.push(position);
            }
        }

        positions
    }
}

impl Display for Player {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = format!("{}: {} ({})", self.color, self.name, self.score);

        f.write_str(&s)
    }
}

impl PlayerState {

}

fn get_player_colors() -> Vec<PlayerColor> {
    use PlayerColor::*;

    vec![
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
    ]
}

impl Display for PlayerColor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        use PlayerColor::*;

        let s = match self {
            BrownCircle => "🟤",
            BrownHeart => "🤎",
            BrownSquare => "🟫",
            GreenCircle => "🟢",
            GreenHeart => "💚",
            GreenSquare => "🟩",
            OrangeCircle => "🟠",
            OrangeHeart => "🧡",
            OrangeSquare => "🟧",
            PinkHeart => "🩷",
            PurpleCircle => "🟣",
            PurpleHeart => "💜",
            PurpleSquare => "🟪",
            RedCircle => "🔴",
            RedHeart => "❤️",
            RedSquare => "🟥",
            WhiteCircle => "⚪",
            WhiteHeart => "🤍",
            WhiteSquare => "⬜",
            YellowCircle => "🟡",
            YellowHeart => "💛",
            YellowSquare => "🟨",
            Default => "🚫"
        };

        f.write_str(s)
    }
}

impl Display for PlayerState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        use PlayerState::*;

        let s = match self {
            Cast(x) => &format!("Cast (y = {:2})", x),
            Cooldown(x) => &format!("Cooldown: {:?} seconds", x),
            Idle => "Idle",
            Absent(x) => &format!("Absert: {:?} seconds", x)
        };

        f.write_str(s)
    }
}
