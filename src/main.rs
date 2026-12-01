use startup::*;

use crate::data::{BotError, bot_err};

mod constants;
mod data;
mod games;
mod handlers;
mod services;
mod startup;
mod util;

#[tokio::main]
async fn main() -> Result<(), BotError> {
    println!("Starting up");

    dotenvy::dotenv()
        .map_err(|e| bot_err(e))?;

    let _ = services::migrate().await
        .map_err(|e| bot_err(e));

    bot_startup().await?;

    Ok(())
}

