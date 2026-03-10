pub struct Item {
    pub name: String,
    pub quantity: u32,
}

pub struct Player {
    pub inventory: Vec<Item>,
}

impl Player {
    pub fn new() -> Self {
        Player {
            inventory: vec![
                Item { name: "Wood".to_string(), quantity: 10 },
                Item { name: "Stone".to_string(), quantity: 5 },
                Item { name: "Cloth".to_string(), quantity: 3 },
                Item { name: "Metal".to_string(), quantity: 8 },
            ],
        }
    }
    
    pub fn display_inventory(&self) {
        for item in &self.inventory {
            println!("{}: {}", item.name, item.quantity);
        }
    }
}