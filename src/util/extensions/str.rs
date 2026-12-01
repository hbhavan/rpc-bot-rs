pub trait StringExtensions {
    fn capitalize(&self) -> String;
}

impl StringExtensions for String {
    fn capitalize(&self) -> String {
        let str1 = capitalize_from_delim(&self, " ");

        capitalize_from_delim(&str1, "-")
    }
}

fn capitalize_from_delim(str: &str, delim: &str) -> String {
        let tokens: Vec<String> = str
            .split(delim)
            .map(|s| {
                let c = s.chars().next().unwrap_or(' ').to_ascii_uppercase();
                let rest = s.get(1..).unwrap_or("");
                format!("{}{}", c, rest)
            })
            .collect();

        tokens.join(delim)
}
