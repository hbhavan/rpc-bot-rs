use serenity::async_trait;
use serenity::model::channel::Message;
use serenity::prelude::*;

pub struct Ping;

#[async_trait]
impl EventHandler for Ping {
    async fn message(&self, ctx: Context, msg: Message) {
        if msg.content == "!ping" {
            msg.channel_id.say(&ctx.http, "Pong!").await
                .expect("Could not ping");

            ()
        }
    }
}
