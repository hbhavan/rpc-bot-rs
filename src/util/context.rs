use serenity::model::{id::{ChannelId, GuildId}, user::User};

use crate::{constants::{ERR_CANNOT_GET_CHANNEL_ID, ERR_CANNOT_GET_GUILD_ID}, data::{BotError, Context, observer::Notification}};
type ContextData<'a> = (GuildId, ChannelId, &'a User);

pub async fn get_context_data<'a>(ctx: &Context<'a>,) -> Result<ContextData<'a>, BotError> {
    ctx.defer().await?;

    let guild_id = ctx
        .guild_id()
        .ok_or(ERR_CANNOT_GET_CHANNEL_ID)?;

    let channel_id = ctx
        .guild_channel().await
        .map(|c| c.id)
        .ok_or(ERR_CANNOT_GET_CHANNEL_ID)?;

    let user = ctx.author();
    let (user_id, user_name) = (user.id, user.name.clone());

    let command_name = ctx.invocation_string();

    ctx
        .data()
        .observer()
        .emit(Notification::Command {
            guild_id,
            channel_id,
            user_id,
            user_name,
            command_name 
        });

    Ok((guild_id, channel_id, user))
}
