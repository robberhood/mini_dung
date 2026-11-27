use crate::traits::{Attack, Damageable};
use rand::Rng;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    Attack,
    UsePotion(String),
    Run,
}

#[derive(Debug)]
pub enum BattleResult {
    PlayerWon,
    EnemyWon,
    EnemyRun,
    PlayerRun,
}
pub struct Character {
    hp: i32,
    damage: i32,
    name: String,
    max_hp: i32,
    weapon_bonus: i32,
    armor_bonus: i32,
}

impl Character {
    pub fn new(name: String, hp: i32, damage: i32) -> Character {
        Character {
            hp,
            damage,
            name,
            max_hp: hp,
            weapon_bonus: 0,
            armor_bonus: 0,
        }
    }
    pub fn get_damage(&self) -> i32 {
        self.damage + self.weapon_bonus
    }
    pub fn get_armor(&self) -> i32 {
        self.armor_bonus
    }
    pub fn get_name(&self) -> &str {
        &self.name
    }
    pub fn get_hp(&self) -> i32 {
        self.hp
    }
    pub fn get_max_hp(&self) -> i32 {
        self.max_hp
    }
    pub fn set_weapon_bonus(&mut self, amount: i32) {
        self.weapon_bonus = amount.max(0);
    }
    pub fn set_armor_bonus(&mut self, amount: i32) {
        self.armor_bonus = amount.max(0);
    }

    pub fn show_stats(&self) {
        println!(
            "{} stats\n{} / {} hp\n{} damage\n{} armor\n",
            self.get_name(),
            self.get_hp(),
            self.get_max_hp(),
            self.get_damage(),
            self.armor_bonus,
        );
    }
}
impl Damageable for Character {
    fn take_damage(&mut self, amount: i32) {
        self.hp = (self.hp - (amount.max(0) - self.armor_bonus).max(1)).max(0);
    }
    fn is_alive(&self) -> bool {
        self.hp > 0
    }
    fn heal(&mut self, amount: i32) {
        self.hp = (self.hp + amount.max(0)).min(self.max_hp);
    }
}
impl Attack for Character {
    fn calculate_damage(&self) -> i32 {
        let mut rng = rand::rng();
        let crit = rng.random_bool(0.2);
        let crit_multiplier: u32 = rng.random_range(0..100);

        if !crit {
            self.get_damage()
        } else {
            match crit_multiplier {
                0..=55 => self.get_damage() * 2,
                56..=90 => self.get_damage() * 3,
                91..=99 => self.get_damage() * 4,
                _ => unreachable!(),
            }
        }
    }
}
