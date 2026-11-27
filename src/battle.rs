use crate::traits::{Attack, Damageable};

pub fn attack<A, T>(attacker: &A, target: &mut T) -> i32
where
    A: Attack,
    T: Damageable,
{
    let damage = attacker.calculate_damage();
    target.take_damage(damage);
    damage
}
