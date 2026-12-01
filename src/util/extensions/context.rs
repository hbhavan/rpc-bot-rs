use serenity::async_trait;

use crate::data::{BotError, Context};

#[async_trait]
pub trait ContextExtensions {
    async fn say_from_result<T: Send + Sync + ToString>(
        &self,
        result: Result<T, BotError>
    ) -> Result<(), BotError>; 

    async fn say_or_err<T: Send + Sync, U: Send + Sync + ToString>(
        &self,
        result: Result<T, BotError>,
        msg: U
    ) -> Result<(), BotError>;
}

#[async_trait]
impl<'a> ContextExtensions for Context<'a> {
    async fn say_from_result<T: Send + Sync + ToString>(
        &self,
        result: Result<T,BotError>
    ) -> Result<(),BotError> {
        self.say(match result {
            Ok(o) => o.to_string(),
            Err(e) => e.to_string()
        }).await?;

        Ok(())
    }

    async fn say_or_err<T: Send + Sync, U: Send + Sync + ToString>(
        &self,
        result: Result<T, BotError>,
        msg: U
    ) -> Result<(),BotError> {
        self.say(match result {
            Ok(_) => msg.to_string(),
            Err(e) => e.to_string()
        }).await?;

        Ok(())
    }
}
