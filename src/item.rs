#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ItemType {
    Potion(i32),
    Sword(i32),
    Armor(i32),
}
#[derive(Debug)]
pub struct Item {
    pub name: String,
    pub item_type: ItemType,
    pub item_cost: i32,
}
