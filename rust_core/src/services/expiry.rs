use crate::models::fridge_item::Date;
use std::collections::BTreeSet;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExpiryEntry {
    pub id: String,
    pub name: String,
    pub expiry: Date,
}

impl ExpiryEntry {
    #[must_use]
    pub fn days_left(&self, today: Date) -> i64 {
        today.days_until(self.expiry)
    }

    #[must_use]
    pub fn status_label(&self, today: Date) -> &'static str {
        let days = self.days_left(today);
        if days < 0 {
            "EXPIRED"
        } else if days <= 3 {
            "USE SOON"
        } else {
            "FRESH"
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExpiryAlert {
    pub title: String,
    pub detail: String,
    pub count: usize,
}

#[derive(Debug, Default, Clone)]
pub struct ExpiryMonitor {
    notified: BTreeSet<String>,
}

impl ExpiryMonitor {
    #[must_use]
    pub fn new(already_notified: BTreeSet<String>) -> Self {
        Self {
            notified: already_notified,
        }
    }

    #[must_use]
    pub fn notified(&self) -> &BTreeSet<String> {
        &self.notified
    }

    pub fn check(&mut self, entries: &[ExpiryEntry], today: Date) -> Vec<ExpiryAlert> {
        let mut expired = Vec::new();
        let mut soon = Vec::new();

        for entry in entries {
            let days = entry.days_left(today);
            if days >= 0 && days > 3 {
                self.notified.remove(&entry.id);
                continue;
            }
            if self.notified.contains(&entry.id) {
                continue;
            }
            self.notified.insert(entry.id.clone());
            if days < 0 {
                expired.push(entry);
            } else {
                soon.push(entry);
            }
        }

        let mut alerts = Vec::new();
        if !expired.is_empty() {
            alerts.push(ExpiryAlert {
                title: format!("{} item(s) past their date", expired.len()),
                detail: expired
                    .iter()
                    .take(3)
                    .map(|e| e.name.as_str())
                    .collect::<Vec<_>>()
                    .join(", "),
                count: expired.len(),
            });
        }
        if !soon.is_empty() {
            alerts.push(ExpiryAlert {
                title: format!("{} item(s) to use soon", soon.len()),
                detail: soon
                    .iter()
                    .take(3)
                    .map(|e| e.name.as_str())
                    .collect::<Vec<_>>()
                    .join(", "),
                count: soon.len(),
            });
        }
        alerts
    }

    #[must_use]
    pub fn encode(&self) -> String {
        let list: Vec<&String> = self.notified.iter().collect();
        serde_json::to_string(&list).unwrap_or_else(|_| "[]".to_string())
    }

    #[must_use]
    pub fn decode(raw: &str) -> BTreeSet<String> {
        let parsed: Result<Vec<String>, _> = serde_json::from_str(raw);
        parsed.unwrap_or_default().into_iter().collect()
    }
}

#[must_use]
pub fn report(entries: &[ExpiryEntry], today: Date) -> String {
    let mut expired: Vec<&ExpiryEntry> = Vec::new();
    let mut soon: Vec<&ExpiryEntry> = Vec::new();
    for entry in entries {
        let days = entry.days_left(today);
        if days < 0 {
            expired.push(entry);
        } else if days <= 3 {
            soon.push(entry);
        }
    }
    expired.sort_by_key(|e| e.days_left(today));
    soon.sort_by_key(|e| e.days_left(today));

    let mut out = String::new();
    out.push_str("leftovr expiry report\n");
    out.push_str("=====================\n\n");

    if expired.is_empty() && soon.is_empty() {
        out.push_str("All good — nothing is expiring in the next 3 days.\n");
        return out;
    }

    if !expired.is_empty() {
        out.push_str(&format!("PAST DATE ({})\n", expired.len()));
        for entry in &expired {
            let days = -entry.days_left(today);
            out.push_str(&format!("  • {} — {} day(s) ago\n", entry.name, days));
        }
        out.push('\n');
    }
    if !soon.is_empty() {
        out.push_str(&format!("USE SOON ({})\n", soon.len()));
        for entry in &soon {
            let days = entry.days_left(today);
            let when = if days == 0 {
                "today".to_string()
            } else {
                format!("in {days} day(s)")
            };
            out.push_str(&format!("  • {} — {}\n", entry.name, when));
        }
        out.push('\n');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::fridge_item::Date;

    fn entry(id: &str, name: &str, days: i64) -> ExpiryEntry {
        ExpiryEntry { id: id.into(), name: name.into(), expiry: Date::new(2026, 12, 8).add_days(days) }
    }

    #[test]
    fn reports_expired_and_soon() {
        let entries = vec![entry("1", "Milk", -1), entry("2", "Eggs", 2), entry("3", "Rice", 10)];
        let r = report(&entries, Date::new(2026, 12, 8));
        assert!(r.contains("PAST DATE"));
        assert!(r.contains("Milk"));
        assert!(r.contains("USE SOON"));
        assert!(r.contains("Eggs"));
        assert!(!r.contains("Rice"));
    }

    #[test]
    fn monitor_dedups_alerts() {
        let mut monitor = ExpiryMonitor::default();
        let entries = vec![entry("1", "Milk", -1)];
        let first = monitor.check(&entries, Date::new(2026, 12, 8));
        assert_eq!(first.len(), 1);
        let second = monitor.check(&entries, Date::new(2026, 12, 8));
        assert!(second.is_empty());
    }
}
