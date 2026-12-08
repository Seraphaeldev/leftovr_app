use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlannedMeal {
    pub id: String,
    #[serde(rename = "recipeId")]
    pub recipe_id: String,
    pub servings: i64,
    pub slot: String,
}

impl PlannedMeal {
    #[must_use]
    pub fn new(id: impl Into<String>, recipe_id: impl Into<String>, servings: i64, slot: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            recipe_id: recipe_id.into(),
            servings,
            slot: slot.into(),
        }
    }
}

pub fn encode_plan(meals: &[PlannedMeal]) -> Result<String, serde_json::Error> {
    serde_json::to_string(meals)
}

pub fn decode_plan(raw: &str) -> Vec<PlannedMeal> {
    serde_json::from_str(raw).unwrap_or_default()
}
