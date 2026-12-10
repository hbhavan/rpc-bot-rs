use std::sync::Arc;

use crate::{data::{BotError, bot_err, observer::Observer}, services::db};

pub async fn db_startup(observer: Arc<Observer>) -> Result<(), BotError> {
    db::migrate(observer).await
        .map_err(|e| bot_err(e))
}
