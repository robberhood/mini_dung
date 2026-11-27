use crate::character::Action;

pub trait Damageable {
    fn take_damage(&mut self, amount: i32);
    fn is_alive(&self) -> bool;
    fn heal(&mut self, amount: i32);
}

pub trait Combatant {
    fn show_name(&self) -> &str;
    fn show_stats(&self);
}

pub trait CanAct {
    fn choose_action(&self) -> Action;
}
pub trait Attack {
    fn calculate_damage(&self) -> i32;
}
