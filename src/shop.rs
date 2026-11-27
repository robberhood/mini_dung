use crate::item::Item;

pub struct Shop {
    pub inventory: Vec<Item>,
}

impl Shop {
    pub fn new() -> Shop {
        Shop {
            inventory: Vec::new(),
        }
    }

    pub fn show_items(&self) {
        println!("{:?}", self.inventory)
    }

    pub fn add_item(&mut self, item: Item) {
        self.inventory.push(item);
    }

    pub fn items(&self) -> &[Item] {
        &self.inventory
    }

    pub fn buy_item(&mut self, name: &str) -> Option<Item> {
        let index = self.inventory.iter().position(|item| item.name == name);

        match index {
            Some(index) => Some(self.inventory.remove(index)),
            None => None,
        }
    }

    pub fn get_item_cost(&self, name: &str) -> Option<i32> {
        let index = self.inventory.iter().position(|item| item.name == name);
        index.map(|index| self.inventory[index].item_cost)
    }
}

impl Default for Shop {
    fn default() -> Self {
        Self::new()
    }
}
