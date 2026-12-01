use std::fmt::Display;

pub type BotError = Box<dyn std::error::Error + Send + Sync>;

#[derive(Debug)]
struct BotErr(String);

impl std::error::Error for BotErr { }

impl Display for BotErr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

pub fn bot_err(e: impl std::error::Error) -> BotError {
    Box::new(BotErr(e.to_string()))
}
