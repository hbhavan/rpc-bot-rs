use crate::data::BotError;

pub trait ButtonHandler<Actions> {
    fn prefix() -> &'static str;

    fn handle_button_press(button_id: &str) -> Result<(), BotError>;

    fn parse_action(button_id: &str) -> Option<Actions>;
}
