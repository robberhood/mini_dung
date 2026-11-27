use crate::character::Action;
use crate::character::Character;
use crate::traits::{Attack, CanAct, Combatant, Damageable};

pub struct Boss {
    character: Character,
}
impl Boss {
    pub fn new(name: String, hp: i32, damage: i32) -> Boss {
        Boss {
            character: Character::new(name, hp, damage),
        }
    }
}

impl Damageable for Boss {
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
impl Combatant for Boss {
    fn show_name(&self) -> &str {
        self.character.get_name()
    }
    fn show_stats(&self) {
        self.character.show_stats();
    }
}

impl CanAct for Boss {
    fn choose_action(&self) -> Action {
        Action::Attack
    }
}

impl Attack for Boss {
    fn calculate_damage(&self) -> i32 {
        if (self.character.get_hp()) < (self.character.get_max_hp() * 30 / 100) {
            self.character.get_damage() * 2
        } else {
            self.character.get_damage()
        }
    }
}
