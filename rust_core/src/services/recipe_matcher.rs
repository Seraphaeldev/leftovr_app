use crate::models::fridge_item::FridgeItem;
use crate::models::recipe::{Recipe, RecipeIngredient, CATALOG};

#[derive(Debug, Clone)]
pub struct RecipeMatch {
    pub recipe: &'static Recipe,
    pub have: Vec<RecipeIngredient>,
    pub missing: Vec<RecipeIngredient>,
}

impl RecipeMatch {
    #[must_use]
    pub fn coverage(&self) -> f64 {
        if self.recipe.ingredients.is_empty() {
            return 0.0;
        }
        self.have.len() as f64 / self.recipe.ingredients.len() as f64
    }

    #[must_use]
    pub fn ready(&self) -> bool {
        self.missing.is_empty()
    }

    #[must_use]
    pub fn coverage_label(&self) -> String {
        format!("{}%", (self.coverage() * 100.0).round() as i32)
    }
}

#[must_use]
pub fn match_recipes(items: &[FridgeItem], query: &str, ready_only: bool) -> Vec<RecipeMatch> {
    let q = query.trim().to_lowercase();
    let mut matches = Vec::new();

    for recipe in CATALOG.iter() {
        if !q.is_empty() && !recipe.title.to_lowercase().contains(&q) {
            continue;
        }

        let mut have = Vec::new();
        let mut missing = Vec::new();
        for ingredient in &recipe.ingredients {
            if have_ingredient(items, ingredient) {
                have.push(ingredient.clone());
            } else {
                missing.push(ingredient.clone());
            }
        }

        let m = RecipeMatch {
            recipe,
            have,
            missing,
        };
        if ready_only && !m.ready() {
            continue;
        }
        matches.push(m);
    }

    matches.sort_by(|a, b| {
        b.coverage()
            .partial_cmp(&a.coverage())
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.recipe.title.cmp(&b.recipe.title))
    });
    matches
}

fn have_ingredient(items: &[FridgeItem], ingredient: &RecipeIngredient) -> bool {
    let wanted = ingredient.name.to_lowercase();
    for item in items {
        let actual = item.name.to_lowercase();
        if actual.contains(&wanted) || wanted.contains(&actual) {
            return true;
        }
        // crude singular/plural tolerance
        if wanted.ends_with('s') && actual.contains(&wanted[..wanted.len() - 1]) {
            return true;
        }
        if actual.ends_with('s') && wanted.contains(&actual[..actual.len() - 1]) {
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::fridge_item::{Date, FridgeItem, ItemCategory};

    fn item(name: &str) -> FridgeItem {
        FridgeItem::new("id", name, ItemCategory::Other, 1, "pcs", Date::new(2026, 12, 20), "")
    }

    #[test]
    fn matches_ready_recipe() {
        let items = vec![item("cheddar"), item("butter"), item("bread")];
        let matches = match_recipes(&items, "", false);
        let cheesy = matches.iter().find(|m| m.recipe.id == "cheesy_toast").unwrap();
        assert!(cheesy.ready());
        assert_eq!(cheesy.missing.len(), 0);
    }

    #[test]
    fn missing_ingredient_reported() {
        let items = vec![item("milk")];
        let matches = match_recipes(&items, "", false);
        let shake = matches.iter().find(|m| m.recipe.id == "milk_shake").unwrap();
        assert!(!shake.ready());
        assert!(shake.missing.iter().any(|i| i.name == "bananas"));
    }
}
