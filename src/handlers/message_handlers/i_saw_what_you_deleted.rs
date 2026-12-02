use std::time::{Instant, SystemTime, UNIX_EPOCH};

use serenity::{async_trait, http};
use serenity::model::channel::Message;
use serenity::model::id::{ChannelId, MessageId};
use serenity::prelude::*;

use crate::data::BotError;

pub async fn i_saw_what_you_deleted(
    ctx: &Context,
    channel_id: &ChannelId,
    deleted_message_id: &MessageId
) -> Result<(), BotError> {
    println!("Triggered delete check");
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64;
    
    let then = deleted_message_id
        .created_at()
        .timestamp();

    let delta = now - then;

    let user_id = ctx.cache
        .message(channel_id, deleted_message_id)
        .map(|m| m.author.id.clone());

    if delta < 5 && let Some(u) = user_id {
        channel_id.say(ctx.http(), 
            format!("I saw what you deleted, <@{}>", &u))
            .await?;
    }

    Ok(())
}

