use crate::character::{self, Character};
use crate::inventory::{self, Inventory};
use crate::item;
use crate::item::ItemType;
use crate::shop;
use crate::traits::{Attack, Combatant, Damageable};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlayerError {
    ItemNotFound,
    NotEnoughGold,
    ItemUnavailable,
    WrongItemType,
    FullHealth,
}

impl std::fmt::Display for PlayerError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let message = match self {
            PlayerError::ItemNotFound => "Item not found",
            PlayerError::NotEnoughGold => "Not enough gold",
            PlayerError::ItemUnavailable => "Item is no longer available",
            PlayerError::WrongItemType => "That item cannot be used for that action",
            PlayerError::FullHealth => "You are already at full health",
        };
        formatter.write_str(message)
    }
}

impl std::error::Error for PlayerError {}

pub struct Player {
    character: Character,
    inventory: Inventory,
    gold: i32,
}

pub struct Enemy {
    character: Character,
    is_boss: bool,
}

impl Player {
    pub fn new(name: String, hp: i32, damage: i32, gold: i32) -> Player {
        Player {
            character: Character::new(name, hp, damage),
            inventory: inventory::Inventory::new(),
            gold,
        }
    }
    pub fn get_gold_value(&self) -> i32 {
        self.gold
    }
    pub fn add_gold(&mut self, amount: i32) {
        self.gold += amount.max(0);
    }
    pub fn get_hp(&self) -> i32 {
        self.character.get_hp()
    }
    pub fn get_max_hp(&self) -> i32 {
        self.character.get_max_hp()
    }
    pub fn get_name(&self) -> &str {
        self.character.get_name()
    }
    pub fn get_damage(&self) -> i32 {
        self.character.get_damage()
    }
    pub fn get_armor(&self) -> i32 {
        self.character.get_armor()
    }
    pub fn items(&self) -> &[item::Item] {
        self.inventory.items()
    }
    pub fn is_equipped(&self, name: &str) -> bool {
        self.inventory.is_equipped(name)
    }
    pub fn add_item(&mut self, name: String, item: ItemType, cost: i32) {
        self.inventory.add_item(name, item, cost);
    }
    pub fn show_items(&self) {
        self.inventory.show_items();
    }
    pub fn remove_item(&mut self, name: &str) {
        if self.inventory.is_equipped(name)
            && let Some(item) = self.inventory.find_item(name)
        {
            match item.item_type {
                ItemType::Sword(_) => self.character.set_weapon_bonus(0),
                ItemType::Armor(_) => self.character.set_armor_bonus(0),
                ItemType::Potion(_) => {}
            }
        }
        self.inventory.remove_item(name);
    }
    pub fn show_stats(&self) {
        self.character.show_stats();
        self.inventory.get_equiped();
    }
    pub fn add_item_after_buy(&mut self, item: item::Item) {
        self.inventory.add_item_after_buy(item);
    }
    pub fn buy_item(&mut self, shop: &mut shop::Shop, name: &str) -> Result<(), PlayerError> {
        let item_cost = shop.get_item_cost(name);
        match item_cost {
            Some(cost) => {
                if cost > self.gold {
                    return Err(PlayerError::NotEnoughGold);
                }
                let bought_item = shop.buy_item(name).ok_or(PlayerError::ItemUnavailable)?;
                self.gold -= cost;
                self.add_item_after_buy(bought_item);
                Ok(())
            }
            None => Err(PlayerError::ItemNotFound),
        }
    }
    pub fn use_potion(&mut self, name: &str) -> Result<i32, PlayerError> {
        let item = self
            .inventory
            .find_item(name)
            .ok_or(PlayerError::ItemNotFound)?;
        let ItemType::Potion(amount) = item.item_type else {
            return Err(PlayerError::WrongItemType);
        };
        if self.character.get_hp() == self.character.get_max_hp() {
            return Err(PlayerError::FullHealth);
        }
        self.inventory
            .use_item(name)
            .ok_or(PlayerError::ItemNotFound)?;
        self.heal(amount);
        Ok(amount)
    }

    pub fn equip_item(&mut self, name: &str) -> Result<(), PlayerError> {
        let item = self
            .inventory
            .find_item(name)
            .ok_or(PlayerError::ItemNotFound)?;
        match item.item_type {
            ItemType::Potion(_) => return Err(PlayerError::WrongItemType),
            ItemType::Sword(damage) => self.character.set_weapon_bonus(damage),
            ItemType::Armor(armor) => self.character.set_armor_bonus(armor),
        }
        self.inventory.equip_item(name);
        Ok(())
    }
}

impl Enemy {
    pub fn new(name: String, hp: i32, damage: i32) -> Enemy {
        Enemy {
            character: character::Character::new(name, hp, damage),
            is_boss: false,
        }
    }
    pub fn new_boss(name: String, hp: i32, damage: i32) -> Enemy {
        Enemy {
            character: character::Character::new(name, hp, damage),
            is_boss: true,
        }
    }
    pub fn name(&self) -> &str {
        self.character.get_name()
    }
    pub fn hp(&self) -> i32 {
        self.character.get_hp()
    }
    pub fn max_hp(&self) -> i32 {
        self.character.get_max_hp()
    }
    pub fn is_boss(&self) -> bool {
        self.is_boss
    }
}

impl Combatant for Player {
    fn show_name(&self) -> &str {
        self.character.get_name()
    }
    fn show_stats(&self) {
        self.character.show_stats();
    }
}

impl Combatant for Enemy {
    fn show_name(&self) -> &str {
        self.character.get_name()
    }
    fn show_stats(&self) {
        self.character.show_stats();
    }
}
impl Damageable for Player {
    fn take_damage(&mut self, amount: i32) {
        self.character.take_damage(amount);
    }

    fn is_alive(&self) -> bool {
        self.character.is_alive()
    }
    fn heal(&mut self, amount: i32) {
        self.character.heal(amount);
    }
}

impl Damageable for Enemy {
    fn is_alive(&self) -> bool {
        self.character.is_alive()
    }
    fn take_damage(&mut self, amount: i32) {
        self.character.take_damage(amount);
    }
    fn heal(&mut self, amount: i32) {
        self.character.heal(amount);
    }
}
impl Attack for Player {
    fn calculate_damage(&self) -> i32 {
        self.character.calculate_damage()
    }
}

impl Attack for Enemy {
    fn calculate_damage(&self) -> i32 {
        let damage = self.character.calculate_damage();
        if self.is_boss && self.character.get_hp() * 100 <= self.character.get_max_hp() * 30 {
            damage * 2
        } else {
            damage
        }
    }
}
