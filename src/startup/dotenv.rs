use std::sync::Arc;

use crate::data::{BotError, bot_err, observer::Observer};

pub fn dotenv_startup(observer: Arc<Observer>) -> Result<(), BotError> {
    observer.log("Reading .env");

    dotenvy::dotenv()
        .map(|_| ())
        .map_err(|e| bot_err(e))
}
