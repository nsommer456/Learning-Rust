mod player;
mod recipe;
mod crafting;

use player::Player;
use crafting::Crafting;

fn main() {
    let mut player = Player::new();
    
    loop {
        println!("\n=== INVENTORY ===");
        player.display_inventory();
        
        println!("\n=== CRAFTING MENU ===");
        println!("1. Stone Sword (5 Wood, 2 Stone)");
        println!("2. Stone Axe (3 Stone, 1 Wood)");
        println!("3. Torch (1 Wood, 1 Cloth)");
        println!("4. Metal Pickaxe (5 Metal, 2 Wood)");
        println!("5. Helmet (3 Metal, 2 Cloth)");
        println!("6. Exit");
        
        let mut choice = String::new();
        std::io::stdin().read_line(&mut choice).unwrap();
        
        match choice.trim() {
            "1" => {
                match Crafting::craft(&mut player, "Stone Sword") {
                    Ok(msg) => println!("{}", msg),
                    Err(e) => println!("Error: {}", e),
                }
            }
            "2" => {
                match Crafting::craft(&mut player, "Stone Axe") {
                    Ok(msg) => println!("{}", msg),
                    Err(e) => println!("Error: {}", e),
                }
            }
            "3" => {
                match Crafting::craft(&mut player, "Torch") {
                    Ok(msg) => println!("{}", msg),
                    Err(e) => println!("Error: {}", e),
                }
            }
            "4" => {
                match Crafting::craft(&mut player, "Metal Pickaxe") {
                    Ok(msg) => println!("{}", msg),
                    Err(e) => println!("Error: {}", e),
                }
            }
            "5" => {
                match Crafting::craft(&mut player, "Helmet") {
                    Ok(msg) => println!("{}", msg),
                    Err(e) => println!("Error: {}", e),
                }
            }
            "6" => break,
            _ => println!("Invalid choice"),
        }
    }
}
