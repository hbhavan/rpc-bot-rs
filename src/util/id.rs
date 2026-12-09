use std::{env, u64};

use serenity::model::id::UserId;

use crate::data::bot_err;


pub fn user_id_from_env(key: &str) -> Option<UserId> {
    env::var(key)
        .map_err(|e| bot_err(e))
        .and_then(|x| u64::from_str_radix(&x, 10)
            .map_err(|e| bot_err(e)))
        .map(|x| UserId::new(x))
        .ok()
}
