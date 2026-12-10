use std::sync::Arc;
use std::time::{Instant, SystemTime, UNIX_EPOCH};
use serenity::model::id::{ChannelId, MessageId};
use serenity::prelude::*;

use crate::data::observer::Observer;
use crate::data::{BotError, BotState};

pub async fn i_saw_what_you_deleted(
    ctx: &Context,
    channel_id: &ChannelId,
    deleted_message_id: &MessageId,
    data: &BotState,
    observer: Arc<Observer>
) -> Result<(), BotError> {
    observer.log("Triggered delete check");
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64;
    
    let then = deleted_message_id
        .created_at()
        .timestamp();

    let delta = now - then;

    let user = ctx.cache
        .message(channel_id, deleted_message_id)
        .map(|m| (m.author.id.clone(), m.author.name.clone()));

    let bot_id = data
        .bot_id();

    if delta < 5 && let Some((user_id, user_name)) = user && bot_id.is_some_and(|b| b != user_id) {
        observer.log(format!("Caught {} lacking", user_name).as_str());
        channel_id.say(ctx.http(), 
            format!("I saw what you deleted, <@{}>", &user_id))
            .await?;
    }

    Ok(())
}

