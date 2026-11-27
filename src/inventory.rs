use crate::item;
use crate::item::Item;
use crate::item::ItemType;

pub struct Inventory {
    inventory: Vec<Item>,
    equipped_weapon: Option<String>,
    equipped_armor: Option<String>,
}

impl Inventory {
    pub fn new() -> Inventory {
        Inventory {
            inventory: Vec::new(),
            equipped_weapon: None,
            equipped_armor: None,
        }
    }

    pub fn add_item(&mut self, name: String, item: ItemType, cost: i32) {
        let new_item = item::Item {
            name,
            item_type: item,
            item_cost: cost,
        };
        self.inventory.push(new_item);
    }

    pub fn add_item_after_buy(&mut self, item: Item) {
        self.inventory.push(item);
    }

    pub fn remove_item(&mut self, name: &str) {
        let index = self.inventory.iter().position(|item| item.name == name);
        let Some(index) = index else {
            return;
        };
        let removed = self.inventory.remove(index);
        match removed.item_type {
            ItemType::Sword(_) => {
                if self.equipped_weapon.as_deref() == Some(name) {
                    self.equipped_weapon = None;
                }
            }
            ItemType::Armor(_) => {
                if self.equipped_armor.as_deref() == Some(name) {
                    self.equipped_armor = None;
                }
            }
            ItemType::Potion(_) => {}
        }
    }
    pub fn get_equiped(&self) {
        println!(
            "Weapon: {}; armor: {}",
            self.equipped_weapon.as_deref().unwrap_or("none"),
            self.equipped_armor.as_deref().unwrap_or("none")
        );
    }

    pub fn is_equipped(&self, name: &str) -> bool {
        self.equipped_weapon.as_deref() == Some(name)
            || self.equipped_armor.as_deref() == Some(name)
    }
    pub fn use_item(&mut self, name: &str) -> Option<Item> {
        let index = self.inventory.iter().position(|item| item.name == name)?;

        Some(self.inventory.remove(index))
    }
    pub fn equip_item(&mut self, name: &str) -> Option<&Item> {
        let index = self.inventory.iter().position(|item| item.name == name)?;
        match self.inventory[index].item_type {
            ItemType::Sword(_) => self.equipped_weapon = Some(name.to_owned()),
            ItemType::Armor(_) => self.equipped_armor = Some(name.to_owned()),
            ItemType::Potion(_) => return None,
        }

        Some(&self.inventory[index])
    }

    pub fn items(&self) -> &[Item] {
        &self.inventory
    }

    pub fn find_item(&self, name: &str) -> Option<&Item> {
        self.inventory.iter().find(|item| item.name == name)
    }
    pub fn show_items(&self) {
        for item in &self.inventory {
            match item.item_type {
                ItemType::Armor(total) => {
                    println!("Item: {} is type: Armor. Stats: {}", item.name, total)
                }
                ItemType::Potion(total) => {
                    println!("Item: {} is type: Potion. Stats: {}", item.name, total)
                }
                ItemType::Sword(total) => {
                    println!("Item: {} is type: Sword. Stats: {}", item.name, total)
                }
            }
        }
    }
}

impl Default for Inventory {
    fn default() -> Self {
        Self::new()
    }
}
