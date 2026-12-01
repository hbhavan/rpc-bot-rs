use std::fmt::Display;

use super::*;

impl Tile {

}

impl Display for Tile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        use Tile::*;

        let s = match self {
            Air => "⬛",
            Fish(f) => &f.to_string(),
            Line => "ℹ️",
            Lure(_) => "⏺️",
            LureWithFish(_, f) => &f.to_string(),
            Player(_, c) => &c.to_string(),
            Water => "🟦",
            Weather(w) => &w.to_string()
        };

        f.write_str(s)
    }
}

