use std::sync::Arc;

use startup::*;

use crate::data::{BotError, bot_err, observer::Observer};

mod constants;
mod data;
mod games;
mod handlers;
mod services;
mod startup;
mod util;

#[tokio::main]
async fn main() -> Result<(), BotError> {
    let mut obs = Observer::new();

    obs.register(|n| Observer::log_notification(n));

    obs.log("Starting up");

    let observer = Arc::new(obs);

    dotenvy::dotenv()
        .map_err(|e| bot_err(e))?;

    let _ = services::migrate(observer.clone()).await
        .map_err(|e| bot_err(e));

    bot_startup(observer.clone()).await?;

    Ok(())
}

