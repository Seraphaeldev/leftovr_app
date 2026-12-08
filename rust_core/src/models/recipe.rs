use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecipeIngredient {
    pub name: String,
    pub quantity: i64,
    pub unit: String,
}

impl RecipeIngredient {
    #[must_use]
    pub fn new(name: impl Into<String>, quantity: i64, unit: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            quantity,
            unit: unit.into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Recipe {
    pub id: String,
    pub title: String,
    pub minutes: i32,
    pub servings: i64,
    pub ingredients: Vec<RecipeIngredient>,
    pub steps: Vec<String>,
}

impl Recipe {
    #[must_use]
    pub fn by_id(id: &str) -> Option<&'static Self> {
        CATALOG.iter().find(|r| r.id == id)
    }
}

pub static CATALOG: std::sync::LazyLock<Vec<Recipe>> = std::sync::LazyLock::new(|| {
    vec![
        Recipe {
            id: "spinach_pasta".into(),
            title: "Creamy Spinach Pasta".into(),
            minutes: 20,
            servings: 2,
            ingredients: vec![
                RecipeIngredient::new("spinach", 1, "bag"),
                RecipeIngredient::new("leftover pasta", 1, "box"),
                RecipeIngredient::new("milk", 1, "cup"),
                RecipeIngredient::new("cheddar", 1, "handful"),
            ],
            steps: vec![
                "Wilt the spinach in a hot pan with a splash of water.".into(),
                "Add the pasta and milk, then simmer until creamy.".into(),
                "Fold through the cheddar and season to taste.".into(),
            ],
        },
        Recipe {
            id: "tomato_omelette".into(),
            title: "Tomato & Cheddar Omelette".into(),
            minutes: 12,
            servings: 1,
            ingredients: vec![
                RecipeIngredient::new("eggs", 3, "pcs"),
                RecipeIngredient::new("tomatoes", 2, "pcs"),
                RecipeIngredient::new("cheddar", 1, "handful"),
            ],
            steps: vec![
                "Beat the eggs and season well.".into(),
                "Cook the tomatoes until soft, then pour in the eggs.".into(),
                "Scatter over the cheddar and fold when just set.".into(),
            ],
        },
        Recipe {
            id: "chicken_rice".into(),
            title: "Simple Chicken & Rice".into(),
            minutes: 30,
            servings: 2,
            ingredients: vec![
                RecipeIngredient::new("chicken breast", 2, "pcs"),
                RecipeIngredient::new("rice", 1, "cup"),
                RecipeIngredient::new("spinach", 1, "bag"),
            ],
            steps: vec![
                "Simmer the rice until tender.".into(),
                "Sear the chicken until golden and cooked through.".into(),
                "Wilt the spinach and serve everything together.".into(),
            ],
        },
        Recipe {
            id: "banana_bread".into(),
            title: "Banana Bread".into(),
            minutes: 50,
            servings: 6,
            ingredients: vec![
                RecipeIngredient::new("bananas", 3, "pcs"),
                RecipeIngredient::new("butter", 1, "tub"),
                RecipeIngredient::new("eggs", 2, "pcs"),
                RecipeIngredient::new("flour", 2, "cups"),
            ],
            steps: vec![
                "Mash the bananas and cream with the butter.".into(),
                "Beat in the eggs, then fold in the flour.".into(),
                "Bake at 175°C until a skewer comes out clean.".into(),
            ],
        },
        Recipe {
            id: "cheesy_toast".into(),
            title: "Cheesy Toast".into(),
            minutes: 8,
            servings: 1,
            ingredients: vec![
                RecipeIngredient::new("cheddar", 1, "handful"),
                RecipeIngredient::new("butter", 1, "pat"),
                RecipeIngredient::new("bread", 2, "slices"),
            ],
            steps: vec![
                "Butter the bread and top with cheddar.".into(),
                "Grill until bubbling and golden.".into(),
            ],
        },
        Recipe {
            id: "garden_salad".into(),
            title: "Garden Salad".into(),
            minutes: 10,
            servings: 2,
            ingredients: vec![
                RecipeIngredient::new("spinach", 1, "bag"),
                RecipeIngredient::new("tomatoes", 3, "pcs"),
                RecipeIngredient::new("olive oil", 1, "tbsp"),
            ],
            steps: vec![
                "Wash and tear the spinach into a bowl.".into(),
                "Chop the tomatoes and add them in.".into(),
                "Dress with olive oil and season.".into(),
            ],
        },
        Recipe {
            id: "milk_shake".into(),
            title: "Chocolate Banana Shake".into(),
            minutes: 5,
            servings: 1,
            ingredients: vec![
                RecipeIngredient::new("milk", 1, "cup"),
                RecipeIngredient::new("bananas", 1, "pcs"),
                RecipeIngredient::new("dark chocolate", 2, "bars"),
            ],
            steps: vec![
                "Blend the milk and banana until smooth.".into(),
                "Add the chocolate and blend again.".into(),
            ],
        },
        Recipe {
            id: "tomato_soup".into(),
            title: "Creamy Tomato Soup".into(),
            minutes: 25,
            servings: 2,
            ingredients: vec![
                RecipeIngredient::new("tomatoes", 5, "pcs"),
                RecipeIngredient::new("milk", 1, "cup"),
                RecipeIngredient::new("butter", 1, "pat"),
            ],
            steps: vec![
                "Simmer the tomatoes until they collapse.".into(),
                "Blend smooth, then stir in the milk and butter.".into(),
            ],
        },
        Recipe {
            id: "fried_rice".into(),
            title: "Egg Fried Rice".into(),
            minutes: 15,
            servings: 2,
            ingredients: vec![
                RecipeIngredient::new("rice", 2, "cups"),
                RecipeIngredient::new("eggs", 2, "pcs"),
                RecipeIngredient::new("soy sauce", 1, "tbsp"),
            ],
            steps: vec![
                "Fry the rice in a hot wok.".into(),
                "Push it aside, scramble the eggs, then combine.".into(),
                "Season with soy sauce and serve.".into(),
            ],
        },
        Recipe {
            id: "chocolate_mousse".into(),
            title: "Quick Chocolate Mousse".into(),
            minutes: 15,
            servings: 2,
            ingredients: vec![
                RecipeIngredient::new("dark chocolate", 2, "bars"),
                RecipeIngredient::new("milk", 1, "cup"),
                RecipeIngredient::new("eggs", 2, "pcs"),
            ],
            steps: vec![
                "Melt the chocolate gently.".into(),
                "Whisk in the milk and egg yolks.".into(),
                "Fold in stiffly beaten whites and chill.".into(),
            ],
        },
    ]
});
