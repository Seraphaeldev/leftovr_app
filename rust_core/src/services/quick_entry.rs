use crate::models::fridge_item::{Date, FridgeItem, ItemCategory};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuickEntry {
    pub name: String,
    pub quantity: i64,
    pub unit: String,
    pub category: ItemCategory,
    pub expiry: Date,
}

impl QuickEntry {
    #[must_use]
    pub fn to_item(&self, id: impl Into<String>) -> FridgeItem {
        FridgeItem::new(
            id,
            self.name.clone(),
            self.category,
            self.quantity,
            self.unit.clone(),
            self.expiry,
            "",
        )
    }

    #[must_use]
    pub fn summary(&self, today: Date) -> String {
        format!(
            "{} × {} · {} · {}",
            self.quantity,
            self.name,
            title_case(self.category.label()),
            when_label(self.expiry, today)
        )
    }
}

fn title_case(value: &str) -> String {
    let mut chars = value.chars();
    match chars.next() {
        None => String::new(),
        Some(first) => {
            let mut out = String::new();
            out.extend(first.to_uppercase());
            out.push_str(&chars.as_str().to_lowercase());
            out
        }
    }
}

fn when_label(date: Date, today: Date) -> String {
    let days = today.days_until(date);
    match days {
        d if d < 0 => "past date".to_string(),
        0 => "use today".to_string(),
        1 => "use tomorrow".to_string(),
        d => format!("use in {d} days"),
    }
}

const UNITS: &[&str] = &[
    "bottle", "bottles", "cans", "can", "pack", "packs", "bag", "bags", "tub", "tubs", "box",
    "boxes", "bars", "bar", "slices", "slice", "cups", "cup", "kg", "g", "l", "ml", "tbsp",
    "pcs", "pc",
];

fn category_words(category: ItemCategory) -> &'static [&'static str] {
    match category {
        ItemCategory::Dairy => &[
            "milk", "cheese", "cheddar", "yogurt", "yoghurt", "butter", "eggs", "egg", "cream",
        ],
        ItemCategory::Produce => &[
            "spinach", "tomato", "tomatoes", "banana", "bananas", "apple", "apples", "carrot",
            "carrots", "lettuce", "onion", "potato", "cucumber", "lemon",
        ],
        ItemCategory::Meat => &["chicken", "beef", "pork", "fish", "salmon", "turkey", "bacon"],
        ItemCategory::Drinks => &["juice", "beer", "soda", "water", "coffee", "tea", "lemonade"],
        ItemCategory::Leftovers => &["leftover", "leftovers", "pasta", "soup", "curry", "rice", "stew"],
        ItemCategory::Snacks => &[
            "chocolate", "chips", "cookie", "cookies", "biscuit", "crisps", "nuts",
        ],
        ItemCategory::Other => &[],
    }
}

#[must_use]
pub fn parse(raw: &str, today: Date) -> Option<QuickEntry> {
    let text = raw.trim();
    if text.is_empty() {
        return None;
    }

    let mut working = text.to_lowercase();
    let mut days: i64 = 7;
    let mut date_set = false;

    // Explicit ISO date wins.
    if let Some((full, iso)) = find_iso_date(&working) {
        if let Some(parsed) = Date::parse(&iso) {
            days = today.days_until(parsed);
            date_set = true;
        }
        working = working.replacen(&full, " ", 1);
    }

    if !date_set {
        if let Some((full, amount, is_week)) = find_relative_days(&working) {
            days = if is_week { amount * 7 } else { amount };
            date_set = true;
            working = working.replacen(&full, " ", 1);
        }
    }

    if !date_set {
        if contains_word(&working, "tomorrow") {
            days = 1;
            date_set = true;
        } else if contains_word(&working, "today") {
            days = 0;
            date_set = true;
        } else if find_next_week(&working).is_some() {
            days = 7;
            date_set = true;
        }
        working = replace_word(&working, "tomorrow", " ");
        working = replace_word(&working, "today", " ");
        working = replace_next_week(&working);
    }
    let _ = date_set;

    // Quantity: leading "2 milk" or "x2 milk".
    let mut quantity: i64 = 1;
    if let Some((full, q)) = find_leading_quantity(&working) {
        quantity = q;
        working = working.replacen(&full, " ", 1);
    } else if let Some((full, q)) = find_x_quantity(&working) {
        quantity = q;
        working = working.replacen(&full, " ", 1);
    }

    // Unit.
    let mut unit = "pcs".to_string();
    for candidate in UNITS {
        if let Some(found) = find_word_token(&working, candidate) {
            unit = (*candidate).to_string();
            working = replace_token_at(&working, &found, " ");
            break;
        }
    }

    // Filler words.
    for filler in ["exp", "expires", "use", "by", "in", "add", "a", "an"] {
        working = replace_word(&working, filler, " ");
    }

    let words: Vec<&str> = working.split_whitespace().collect();
    if words.is_empty() {
        return None;
    }

    let name = words
        .iter()
        .map(|w| capitalize(w))
        .collect::<Vec<_>>()
        .join(" ");
    let lowered = name.to_lowercase();

    let mut category = ItemCategory::Other;
    for cat in ItemCategory::ALL {
        if category_words(cat).iter().any(|word| lowered.contains(word)) {
            category = cat;
            break;
        }
    }

    Some(QuickEntry {
        name,
        quantity: if quantity < 1 { 1 } else { quantity },
        unit,
        category,
        expiry: today.add_days(days),
    })
}

fn capitalize(word: &str) -> String {
    let mut chars = word.chars();
    match chars.next() {
        None => String::new(),
        Some(first) => {
            let mut out = String::new();
            out.extend(first.to_uppercase());
            out.push_str(chars.as_str());
            out
        }
    }
}

fn contains_word(haystack: &str, needle: &str) -> bool {
    haystack
        .split(|c: char| !c.is_alphanumeric())
        .any(|w| w == needle)
}

fn replace_word(haystack: &str, needle: &str, replacement: &str) -> String {
    let mut out = String::new();
    let mut i = 0;
    while i < haystack.len() {
        let rest = &haystack[i..];
        let Some(rel) = rest.find(needle) else {
            out.push_str(rest);
            break;
        };
        let start = i + rel;
        let end = start + needle.len();
        let before_ok = start == 0 || !haystack[..start].chars().next_back().is_some_and(char_is_word);
        let after_ok = end == haystack.len() || !haystack[end..].chars().next().is_some_and(char_is_word);
        if before_ok && after_ok {
            out.push_str(&haystack[i..start]);
            out.push_str(replacement);
            i = end;
        } else {
            // advance by one char to avoid getting stuck
            out.push_str(&haystack[i..start]);
            let ch = haystack[start..].chars().next().unwrap();
            out.push(ch);
            i = start + ch.len_utf8();
        }
    }
    out
}

fn char_is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

fn find_next_week(s: &str) -> Option<(usize, usize)> {
    let lower = s.to_lowercase();
    let mut i = 0;
    while i < lower.len() {
        let Some(rel) = lower[i..].find("next") else {
            return None;
        };
        let start = i + rel;
        let after_next = start + "next".len();
        let before_ok = start == 0 || !lower[..start].chars().next_back().is_some_and(char_is_word);
        if !before_ok {
            i = start + "next".len();
            continue;
        }
        let mut j = after_next;
        let mut saw_space = false;
        while j < lower.len() {
            let ch = lower[j..].chars().next().unwrap();
            if ch.is_whitespace() {
                saw_space = true;
                j += ch.len_utf8();
            } else {
                break;
            }
        }
        if !saw_space {
            i = after_next;
            continue;
        }
        if lower[j..].starts_with("week") {
            let end = j + "week".len();
            let after_ok = end == lower.len() || !lower[end..].chars().next().is_some_and(char_is_word);
            if after_ok {
                return Some((start, end));
            }
        }
        i = after_next;
    }
    None
}

fn replace_next_week(s: &str) -> String {
    let mut out = s.to_string();
    while let Some((start, end)) = find_next_week(&out) {
        out.replace_range(start..end, " ");
    }
    out
}

fn find_iso_date(s: &str) -> Option<(String, String)> {
    // match YYYY-MM-DD on char boundaries
    let chars: Vec<(usize, char)> = s.char_indices().collect();
    if chars.len() < 10 {
        return None;
    }
    for w in 0..=chars.len() - 10 {
        let start = chars[w].0;
        let end = if w + 10 < chars.len() { chars[w + 10].0 } else { s.len() };
        let window = &s[start..end];
        let b: Vec<char> = window.chars().collect();
        if b.len() != 10 {
            continue;
        }
        if b[4] == '-'
            && b[7] == '-'
            && b[0..4].iter().all(|c| c.is_ascii_digit())
            && b[5..7].iter().all(|c| c.is_ascii_digit())
            && b[8..10].iter().all(|c| c.is_ascii_digit())
        {
            let before_ok = start == 0 || !s[..start].chars().next_back().is_some_and(char_is_word);
            let after_ok = end == s.len() || !s[end..].chars().next().is_some_and(char_is_word);
            if before_ok && after_ok {
                return Some((window.to_string(), window.to_string()));
            }
        }
    }
    None
}

fn find_relative_days(s: &str) -> Option<(String, i64, bool)> {
    // (\d+)\s*(d|days?|w|weeks?) as word
    let chars: Vec<(usize, char)> = s.char_indices().collect();
    let mut idx = 0;
    while idx < chars.len() {
        if chars[idx].1.is_ascii_digit() {
            let start = chars[idx].0;
            let mut end_idx = idx;
            while end_idx < chars.len() && chars[end_idx].1.is_ascii_digit() {
                end_idx += 1;
            }
            let num_str: String = chars[idx..end_idx].iter().map(|(_, c)| *c).collect();
            let mut j = end_idx;
            while j < chars.len() && chars[j].1.is_whitespace() {
                j += 1;
            }
            // read unit token
            let unit_start = j;
            while j < chars.len() && chars[j].1.is_alphabetic() {
                j += 1;
            }
            let unit: String = chars[unit_start..j].iter().map(|(_, c)| *c).collect();
            let is_week = matches!(unit.as_str(), "w" | "week" | "weeks");
            let is_day = matches!(unit.as_str(), "d" | "day" | "days");
            if (is_week || is_day) && !num_str.is_empty() {
                // word boundary checks
                let before_ok = start == 0 || !char_is_word(s.as_bytes()[start - 1] as char);
                let end_byte = if j < chars.len() { chars[j].0 } else { s.len() };
                let after_ok = end_byte == s.len() || !char_is_word(s.as_bytes().get(end_byte).copied().unwrap_or(b' ') as char);
                if before_ok && after_ok {
                    if let Ok(n) = num_str.parse::<i64>() {
                        let full = s[start..end_byte].to_string();
                        return Some((full, n, is_week));
                    }
                }
            }
            idx = end_idx;
        } else {
            idx += 1;
        }
    }
    None
}

fn find_leading_quantity(s: &str) -> Option<(String, i64)> {
    let trimmed = s.trim_start();
    let offset = s.len() - trimmed.len();
    let mut chars = trimmed.char_indices();
    let mut end = 0;
    let mut saw = false;
    for (i, c) in trimmed.char_indices() {
        if c.is_ascii_digit() {
            end = i + c.len_utf8();
            saw = true;
        } else {
            break;
        }
    }
    if !saw {
        return None;
    }
    // must be followed by whitespace
    let rest = &trimmed[end..];
    if rest.is_empty() || !rest.chars().next().is_some_and(char::is_whitespace) {
        return None;
    }
    let num_str = &trimmed[..end];
    let n: i64 = num_str.parse().ok()?;
    // include trailing spaces in the matched token for replacement
    let mut full_end = end;
    for (i, c) in rest.char_indices() {
        if c.is_whitespace() {
            full_end = end + i + c.len_utf8();
        } else {
            break;
        }
    }
    let _ = chars.next();
    let _ = offset;
    Some((trimmed[..full_end].to_string(), n))
}

fn find_x_quantity(s: &str) -> Option<(String, i64)> {
    // find \bx\s*(\d+)\b
    let bytes = s.as_bytes();
    let chars: Vec<(usize, char)> = s.char_indices().collect();
    let mut i = 0;
    while i < chars.len() {
        let (pos, c) = chars[i];
        if c == 'x' {
            let before_ok = pos == 0 || !char_is_word(bytes[pos - 1] as char);
            if before_ok {
                let mut j = i + 1;
                while j < chars.len() && chars[j].1.is_whitespace() {
                    j += 1;
                }
                let num_start = j;
                while j < chars.len() && chars[j].1.is_ascii_digit() {
                    j += 1;
                }
                if j > num_start {
                    let end_byte = if j < chars.len() { chars[j].0 } else { s.len() };
                    let after_ok = end_byte == s.len() || !char_is_word(bytes.get(end_byte).copied().unwrap_or(b' ') as char);
                    if after_ok {
                        let num_str: String = chars[num_start..j].iter().map(|(_, c)| *c).collect();
                        if let Ok(n) = num_str.parse::<i64>() {
                            return Some((s[pos..end_byte].to_string(), n));
                        }
                    }
                }
            }
        }
        i += 1;
    }
    None
}

fn find_word_token(haystack: &str, needle: &str) -> Option<String> {
    if contains_word(haystack, needle) {
        Some(needle.to_string())
    } else {
        None
    }
}

fn replace_token_at(haystack: &str, needle: &str, replacement: &str) -> String {
    replace_word(haystack, needle, replacement)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::fridge_item::Date;

    fn today() -> Date {
        Date::new(2026, 12, 8)
    }

    #[test]
    fn parses_basic_quantity_days() {
        let e = parse("2 milk 3d", today()).unwrap();
        assert_eq!(e.name, "Milk");
        assert_eq!(e.quantity, 2);
        assert_eq!(e.category, ItemCategory::Dairy);
        assert_eq!(e.expiry, Date::new(2026, 12, 11));
    }

    #[test]
    fn parses_tomorrow() {
        let e = parse("eggs x6 tomorrow", today()).unwrap();
        assert_eq!(e.name, "Eggs");
        assert_eq!(e.quantity, 6);
        assert_eq!(e.expiry, Date::new(2026, 12, 9));
    }

    #[test]
    fn parses_iso_date() {
        let e = parse("spinach exp 2026-12-01", today()).unwrap();
        assert_eq!(e.name, "Spinach");
        assert_eq!(e.expiry, Date::new(2026, 12, 1));
        assert_eq!(e.category, ItemCategory::Produce);
    }

    #[test]
    fn parses_plain_name_defaults() {
        let e = parse("bananas", today()).unwrap();
        assert_eq!(e.name, "Bananas");
        assert_eq!(e.quantity, 1);
        assert_eq!(e.unit, "pcs");
        assert_eq!(e.expiry, Date::new(2026, 12, 15));
    }

    #[test]
    fn empty_returns_none() {
        assert!(parse("   ", today()).is_none());
    }

    #[test]
    fn utf8_name_does_not_panic() {
        let e = parse("café latte 2026-12-10", today()).unwrap();
        assert_eq!(e.name, "Café Latte");
        assert_eq!(e.expiry, Date::new(2026, 12, 10));
    }

    #[test]
    fn next_week_double_space() {
        let e = parse("milk next  week", today()).unwrap();
        assert_eq!(e.name, "Milk");
        assert_eq!(e.expiry, Date::new(2026, 12, 15));
    }
}
