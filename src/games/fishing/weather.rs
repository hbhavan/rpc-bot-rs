use super::Weather;

impl ToString for Weather {
    fn to_string(&self) -> String {
        use Weather::*;

        let s = match self {
            Normal => "☁️",
            Sun => "🌞",
            Rain => "⛈️",
            Wind(_) => "💨"
        };

        String::from(s)
    }
}
