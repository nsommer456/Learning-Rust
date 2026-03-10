use crate::player::Player;
use crate::recipe::Recipe;

pub struct Crafting;

impl Crafting {
    pub fn craft(player: &mut Player, recipe_name: &str) -> Result<String, String> {
        let recipes= Recipe::get_recipes();

        let recipe = recipes.iter()
            .find(|r| r.name == recipe_name)
            .ok_or("Recipe not found")?;
        
        // Check if player has ingredients
        for (item_name, amount) in &recipe.ingredients {
            let item = player.inventory.iter()
                .find(|i| i.name == *item_name)
                .ok_or(format!("Missing {}", item_name))?;

            if item.quantity < *amount {
                return Err(format!("Not enough {}", item_name));
            }
        }
        
        // Remove ingredients
        for (item_name, amount) in &recipe.ingredients {
            if let Some(item) = player.inventory.iter_mut()
                .find(|i| i.name == *item_name) {
                item.quantity -= amount;
            }
        }
        
        // Add result
        if let Some(item) = player.inventory.iter_mut()
            .find(|i| i.name == recipe.result.0) {
            item.quantity += recipe.result.1;
        } else {
            player.inventory.push(crate::player::Item {
                name: recipe.result.0.clone(),
                quantity: recipe.result.1,
            });
        }
        
        Ok(format!("Crafted {}!", recipe_name))
    }
}