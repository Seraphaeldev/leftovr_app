use crate::models::fridge_item::Date;
use crate::models::meal_plan::PlannedMeal;
use crate::models::recipe::Recipe;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShoppingItem {
    pub name: String,
    pub quantity: i32,
    pub unit: String,
}

#[derive(Debug, Clone)]
struct Need {
    name: String,
    unit: String,
    quantity: i32,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct StockItem {
    pub name: String,
    pub quantity: i32,
    pub unit: String,
}

#[must_use]
pub fn shopping_list(plan: &[PlannedMeal], stock: &[StockItem]) -> Vec<ShoppingItem> {
    let mut needs: std::collections::BTreeMap<String, Need> = std::collections::BTreeMap::new();

    for meal in plan {
        let Some(recipe) = Recipe::by_id(&meal.recipe_id) else {
            continue;
        };
        for ingredient in &recipe.ingredients {
            let key = format!(
                "{}|{}",
                ingredient.name.trim().to_lowercase(),
                normalize_unit(&ingredient.unit)
            );
            let need = needs.entry(key).or_insert_with(|| Need {
                name: ingredient.name.clone(),
                unit: ingredient.unit.clone(),
                quantity: 0,
            });
            let scaled = ((ingredient.quantity as f64) * (meal.servings as f64)
                / (recipe.servings as f64))
                .ceil() as i32;
            need.quantity += scaled;
        }
    }

    let mut totals: std::collections::BTreeMap<String, ShoppingItem> = std::collections::BTreeMap::new();
    for need in needs.values() {
        let available: i32 = stock
            .iter()
            .filter(|s| matches_name(&s.name, &need.name))
            .map(|s| available_in_unit(s, &need.unit))
            .sum();
        let short = need.quantity - available;
        if short <= 0 {
            continue;
        }
        let key = format!(
            "{}|{}",
            need.name.trim().to_lowercase(),
            normalize_unit(&need.unit)
        );
        totals.insert(
            key,
            ShoppingItem {
                name: need.name.clone(),
                quantity: short,
                unit: need.unit.clone(),
            },
        );
    }

    let mut items: Vec<ShoppingItem> = totals.into_values().collect();
    items.sort_by(|a, b| a.name.cmp(&b.name));
    items
}

fn available_in_unit(item: &StockItem, unit: &str) -> i32 {
    if normalize_unit(&item.unit) == normalize_unit(unit) {
        item.quantity
    } else {
        0
    }
}

fn normalize_unit(unit: &str) -> String {
    let value = unit.trim().to_lowercase();
    if value.len() > 1 && value.ends_with('s') {
        value[..value.len() - 1].to_string()
    } else {
        value
    }
}

fn matches_name(actual: &str, wanted: &str) -> bool {
    let a = actual.to_lowercase();
    let w = wanted.to_lowercase();
    if a.contains(&w) || w.contains(&a) {
        return true;
    }
    if w.ends_with('s') && a.contains(&w[..w.len() - 1]) {
        return true;
    }
    if a.ends_with('s') && w.contains(&a[..a.len() - 1]) {
        return true;
    }
    false
}

#[must_use]
pub fn render(plan: &[PlannedMeal], shopping: &[ShoppingItem], now: Date) -> String {
    let mut out = String::new();
    out.push_str("# leftovr shopping list\n\n");
    out.push_str(&format!(
        "_Generated {} · offline · no account needed_\n\n",
        format_date(now)
    ));
    out.push_str("## Shopping\n\n");

    if shopping.is_empty() {
        out.push_str("_Nothing to buy — you already have everything planned._\n");
    } else {
        for item in shopping {
            out.push_str(&format!(
                "- [ ] {} × {} ({})\n",
                item.quantity, item.name, item.unit
            ));
        }
    }

    out.push_str("\n## Meal plan\n\n");
    if plan.is_empty() {
        out.push_str("_No meals planned yet._\n");
    } else {
        for meal in plan {
            let title = Recipe::by_id(&meal.recipe_id)
                .map(|r| r.title.as_str())
                .unwrap_or(meal.recipe_id.as_str());
            out.push_str(&format!(
                "- **{}** — {} serving(s), {}\n",
                title, meal.servings, meal.slot
            ));
        }
    }

    out.push_str("\n---\n\nMade locally with leftovr.\n");
    out
}

fn format_date(date: Date) -> String {
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let month = MONTHS
        .get(date.month.saturating_sub(1) as usize)
        .copied()
        .unwrap_or("???");
    format!("{:02} {} {}", date.day, month, date.year)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::meal_plan::PlannedMeal;

    #[test]
    fn aggregates_and_subtracts_stock() {
        let plan = vec![
            PlannedMeal::new("p1", "cheesy_toast", 1, "Dinner"),
        ];
        let stock = vec![
            StockItem { name: "cheddar".into(), quantity: 1, unit: "handful".into() },
            // butter missing, bread missing
        ];
        let list = shopping_list(&plan, &stock);
        assert!(list.iter().any(|i| i.name == "butter"));
        assert!(list.iter().any(|i| i.name == "bread"));
        assert!(!list.iter().any(|i| i.name == "cheddar"));
    }

    #[test]
    fn render_includes_plan() {
        let plan = vec![PlannedMeal::new("p1", "cheesy_toast", 2, "Dinner")];
        let md = render(&plan, &[], Date::new(2026, 12, 8));
        assert!(md.contains("Cheesy Toast"));
        assert!(md.contains("Nothing to buy"));
    }
}
