
use std::fmt::Display;

use super::*;

impl Fish {
    pub fn move_fish(&self, max_width: usize) -> Option<(usize, usize)> {
        match self.direction {
            Direction::Left => self.move_left(),
            Direction::Right => self.move_right(max_width)
        }
    }

    fn move_left(&self) -> Option<(usize, usize)> {
        match self.position.0 as i32 - 1 {
            i if i < 0 => None,
            i => Some((i as usize, self.position.1))
        }
    }

    fn move_right(&self, max_width: usize) -> Option<(usize, usize)> {
        match self.position.0 + 1 {
            i if i > max_width => None,
            i => Some((i, self.position.1))
        }
    }
}

impl Display for Fish {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let (x, y) = self.position;

        let s = format!(
            "{:4} - {} @ ({:2}, {:2})",
            self.fish_id.0,
            self.fish_type,
            x,
            y);

        f.write_str(&s)
    }
}

impl Display for FishId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = format!("{}", self.0);

        f.write_str(&s)
    }
}

impl Display for FishType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        use FishType::*;

        let s = match self {
            Normal => "🐟",
            Shark => "🦈",
            Squid => "🦑",
            Tropical => "🐠"
       };

        f.write_str(s)
    }
}
