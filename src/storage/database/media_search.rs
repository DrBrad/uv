#[derive(Debug, Clone, Default)]
pub struct MediaSearch {
    pub title: String,
    pub tags: Vec<String>,
    pub categories: Vec<String>,
}

impl MediaSearch {
    
    pub fn parse(search: &str) -> Self {
        let mut result = Self::default();
        let mut title = Vec::new();
        let mut chars = search.chars().peekable();

        while let Some(&ch) = chars.peek() {
            if ch.is_whitespace() {
                chars.next();
                continue;
            }

            let prefix = match ch {
                '#' | '@' => chars.next(),
                _ => None,
            };

            let mut value = String::new();

            if chars.peek() == Some(&'"') {
                chars.next();

                while let Some(ch) = chars.next() {
                    if ch == '"' {
                        break;
                    }

                    value.push(ch);
                }
            } else {
                while let Some(&ch) = chars.peek() {
                    if ch.is_whitespace() {
                        break;
                    }

                    value.push(ch);
                    chars.next();
                }
            }

            let value = value.trim().to_string();

            if value.is_empty() {
                continue;
            }

            match prefix {
                Some('#') => result.tags.push(value),
                Some('@') => result.categories.push(value),
                _ => title.push(value),
            }
        }

        result.title = title.join(" ");
        result
    }
}
