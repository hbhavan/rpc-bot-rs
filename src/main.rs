use startup::*;

use crate::data::{BotError};

mod constants;
mod data;
mod games;
mod handlers;
mod services;
mod startup;
mod util;

#[tokio::main]
async fn main() -> Result<(), BotError> {
    let observer = observer_startup();

    dotenv_startup(observer.clone())?;

    //db_startup(observer.clone()).await?;

    bot_startup(observer.clone()).await?;

    Ok(())
}
