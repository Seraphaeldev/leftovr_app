use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ItemCategory {
    Dairy,
    Produce,
    Meat,
    Drinks,
    Leftovers,
    Snacks,
    Other,
}

impl ItemCategory {
    pub const ALL: [Self; 7] = [
        Self::Dairy,
        Self::Produce,
        Self::Meat,
        Self::Drinks,
        Self::Leftovers,
        Self::Snacks,
        Self::Other,
    ];

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Dairy => "DAIRY",
            Self::Produce => "PRODUCE",
            Self::Meat => "MEAT",
            Self::Drinks => "DRINKS",
            Self::Leftovers => "LEFTOVERS",
            Self::Snacks => "SNACKS",
            Self::Other => "OTHER",
        }
    }

    #[must_use]
    pub const fn icon(self) -> &'static str {
        match self {
            Self::Dairy => "🥛",
            Self::Produce => "🥬",
            Self::Meat => "🍖",
            Self::Drinks => "🥤",
            Self::Leftovers => "🥡",
            Self::Snacks => "🍪",
            Self::Other => "📦",
        }
    }
}

impl fmt::Display for ItemCategory {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.label())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExpiryStatus {
    Fresh,
    Soon,
    Expired,
}

impl ExpiryStatus {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Fresh => "FRESH",
            Self::Soon => "SOON",
            Self::Expired => "OUTDATED",
        }
    }
}

/// A simple calendar date (local, no timezone). Used for expiry calculations.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Date {
    pub year: i32,
    pub month: u32,
    pub day: u32,
}

impl Date {
    #[must_use]
    pub const fn new(year: i32, month: u32, day: u32) -> Self {
        Self { year, month, day }
    }

    /// Parse `YYYY-MM-DD`.
    pub fn parse(value: &str) -> Option<Self> {
        let parts: Vec<&str> = value.trim().split('-').collect();
        if parts.len() != 3 {
            return None;
        }
        let year = parts[0].parse().ok()?;
        let month = parts[1].parse().ok()?;
        let day = parts[2].parse().ok()?;
        if !(1..=12).contains(&month) || !(1..=31).contains(&day) {
            return None;
        }
        Some(Self { year, month, day })
    }

    #[must_use]
    pub fn days_since_epoch(self) -> i64 {
        // Days from civil algorithm (Howard Hinnant).
        let (y, m, d) = (i64::from(self.year), i64::from(self.month), i64::from(self.day));
        let y = y - i64::from(m <= 2);
        let era = if y >= 0 { y } else { y - 399 } / 400;
        let yoe = y - era * 400;
        let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        era * 146_097 + doe - 719_468
    }

    #[must_use]
    pub fn from_days_since_epoch(days: i64) -> Self {
        let z = days + 719_468;
        let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
        let doe = z - era * 146_097;
        let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
        let y = yoe + era * 400;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let d = doy - (153 * mp + 2) / 5 + 1;
        let m = if mp < 10 { mp + 3 } else { mp - 9 };
        let year = y + i64::from(m <= 2);
        Self {
            year: year as i32,
            month: m as u32,
            day: d as u32,
        }
    }

    #[must_use]
    pub fn add_days(self, days: i64) -> Self {
        Self::from_days_since_epoch(self.days_since_epoch() + days)
    }

    #[must_use]
    pub fn days_until(self, other: Self) -> i64 {
        other.days_since_epoch() - self.days_since_epoch()
    }

    #[must_use]
    pub fn today() -> Self {
        // Use system time; fall back to epoch-ish date if unavailable.
        let secs = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_secs() as i64);
        Self::from_days_since_epoch(secs / 86_400)
    }
}

impl fmt::Display for Date {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FridgeItem {
    pub id: String,
    pub name: String,
    pub category: ItemCategory,
    pub quantity: i32,
    pub unit: String,
    pub expiry: String, // YYYY-MM-DD for JSON compatibility
    #[serde(default)]
    pub notes: String,
}

impl FridgeItem {
    #[must_use]
    pub fn new(
        id: impl Into<String>,
        name: impl Into<String>,
        category: ItemCategory,
        quantity: i32,
        unit: impl Into<String>,
        expiry: Date,
        notes: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            category,
            quantity,
            unit: unit.into(),
            expiry: expiry.to_string(),
            notes: notes.into(),
        }
    }

    #[must_use]
    pub fn expiry_date(&self) -> Option<Date> {
        Date::parse(&self.expiry)
    }

    #[must_use]
    pub fn days_left(&self, today: Date) -> i64 {
        self.expiry_date()
            .map_or(0, |exp| today.days_until(exp))
    }

    #[must_use]
    pub fn status(&self, today: Date) -> ExpiryStatus {
        let days = self.days_left(today);
        if days < 0 {
            ExpiryStatus::Expired
        } else if days <= 3 {
            ExpiryStatus::Soon
        } else {
            ExpiryStatus::Fresh
        }
    }

    #[must_use]
    pub fn with_quantity(&self, quantity: i32) -> Self {
        let mut next = self.clone();
        next.quantity = quantity;
        next
    }
}

pub fn encode_items(items: &[FridgeItem]) -> Result<String, serde_json::Error> {
    serde_json::to_string(items)
}

pub fn decode_items(raw: &str) -> Vec<FridgeItem> {
    serde_json::from_str(raw).unwrap_or_default()
}

#[must_use]
pub fn seed_items(today: Date) -> Vec<FridgeItem> {
    let d = |days: i64| today.add_days(days).to_string();
    vec![
        FridgeItem { id: "seed-1".into(), name: "Milk".into(), category: ItemCategory::Dairy, quantity: 1, unit: "L".into(), expiry: d(2), notes: String::new() },
        FridgeItem { id: "seed-2".into(), name: "Eggs".into(), category: ItemCategory::Dairy, quantity: 8, unit: "pcs".into(), expiry: d(12), notes: String::new() },
        FridgeItem { id: "seed-3".into(), name: "Cheddar".into(), category: ItemCategory::Dairy, quantity: 1, unit: "pack".into(), expiry: d(6), notes: String::new() },
        FridgeItem { id: "seed-4".into(), name: "Butter".into(), category: ItemCategory::Dairy, quantity: 1, unit: "tub".into(), expiry: d(20), notes: String::new() },
        FridgeItem { id: "seed-5".into(), name: "Spinach".into(), category: ItemCategory::Produce, quantity: 1, unit: "bag".into(), expiry: d(1), notes: String::new() },
        FridgeItem { id: "seed-6".into(), name: "Tomatoes".into(), category: ItemCategory::Produce, quantity: 4, unit: "pcs".into(), expiry: d(5), notes: String::new() },
        FridgeItem { id: "seed-7".into(), name: "Bananas".into(), category: ItemCategory::Produce, quantity: 6, unit: "pcs".into(), expiry: d(4), notes: String::new() },
        FridgeItem { id: "seed-8".into(), name: "Chicken breast".into(), category: ItemCategory::Meat, quantity: 2, unit: "pcs".into(), expiry: d(-1), notes: String::new() },
        FridgeItem { id: "seed-9".into(), name: "Orange juice".into(), category: ItemCategory::Drinks, quantity: 1, unit: "bottle".into(), expiry: d(9), notes: String::new() },
        FridgeItem { id: "seed-10".into(), name: "Craft beer".into(), category: ItemCategory::Drinks, quantity: 6, unit: "cans".into(), expiry: d(30), notes: String::new() },
        FridgeItem { id: "seed-11".into(), name: "Leftover pasta".into(), category: ItemCategory::Leftovers, quantity: 1, unit: "box".into(), expiry: d(0), notes: String::new() },
        FridgeItem { id: "seed-12".into(), name: "Dark chocolate".into(), category: ItemCategory::Snacks, quantity: 2, unit: "bars".into(), expiry: d(60), notes: String::new() },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_round_trip_matches_shape() {
        let item = FridgeItem::new("id1", "Milk", ItemCategory::Dairy, 1, "L", Date::new(2026, 12, 10), "");
        let json = encode_items(&[item]).unwrap();
        assert!(json.contains("\"category\":\"dairy\""));
        assert!(json.contains("\"expiry\":\"2026-12-10\""));
        let back = decode_items(&json);
        assert_eq!(back.len(), 1);
        assert_eq!(back[0].name, "Milk");
        assert_eq!(back[0].category, ItemCategory::Dairy);
    }

    #[test]
    fn days_left_and_status() {
        let today = Date::new(2026, 12, 8);
        let item = FridgeItem::new("id", "X", ItemCategory::Other, 1, "pcs", Date::new(2026, 12, 7), "");
        assert_eq!(item.days_left(today), -1);
        assert_eq!(item.status(today), ExpiryStatus::Expired);
    }
}
