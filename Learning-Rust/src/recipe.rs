pub struct Recipe {
    pub name: String,
    pub ingredients: Vec<(String, u32)>,
    pub result: (String, u32),
}

impl Recipe {
    pub fn get_recipes() -> Vec<Recipe> {
        vec![
            Recipe {
                name: "Stone Sword".to_string(),
                ingredients: vec![("Wood".to_string(), 5), ("Stone".to_string(), 2)],
                result: ("Stone Sword".to_string(), 1),
            },
            Recipe {
                name: "Stone Axe".to_string(),
                ingredients: vec![("Stone".to_string(), 3), ("Wood".to_string(), 1)],
                result: ("Stone Axe".to_string(), 1),
            },
            Recipe {
                name: "Torch".to_string(),
                ingredients: vec![("Wood".to_string(), 1), ("Cloth".to_string(), 1)],
                result: ("Torch".to_string(), 1),
            },
            Recipe {
                name: "Metal Pickaxe".to_string(),
                ingredients: vec![("Metal".to_string(), 5), ("Wood".to_string(), 2)],
                result: ("Metal Pickaxe".to_string(), 1),
            },
            Recipe {
                name: "Helmet".to_string(),
                ingredients: vec![("Metal".to_string(), 3), ("Cloth".to_string(), 2)],
                result: ("Helmet".to_string(), 1),
            }
        ]
    }
}