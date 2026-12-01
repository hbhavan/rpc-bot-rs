use std::{fmt::Display, str::FromStr};

use crate::{data::BotError, games::Reaction};

impl Reaction {
    pub fn reactions() -> Vec<Reaction> {
        use Reaction::*;

        vec![A, B, C, D, E, F, G, H, I, J, K, L]
    }
}

impl Display for Reaction{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        use Reaction::*;

        let s = match self {
            A => "✨",
            B => "🧼",
            C => "💙",
            D => "🍼",
            E => "🍗",
            F => "🎲",
            G => "🔫",
            H => "🗿",
            I => "🗼",
            J => "👢",
            K => "📉",
            L => "🚽"
        };

        f.write_str(s)
    }
}

impl FromStr for Reaction {
    type Err = BotError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        use Reaction::*;

        match s.trim() {
            "✨" => Ok(A),
            "🧼" => Ok(B),
            "💙" => Ok(C),
            "🍼" => Ok(D),
            "🍗" => Ok(E),
            "🎲" => Ok(F),
            "🔫" => Ok(G),
            "🗿" => Ok(H),
            "🗼" => Ok(I),
            "👢" => Ok(J),
            "📉" => Ok(K),
            "🚽" => Ok(L),
            _ => Err("Invalid reaction".into())
        }
    }
}
