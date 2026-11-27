use crate::{
    battle,
    item::{Item, ItemType},
    player::{Enemy, Player, PlayerError},
    shop::Shop,
    traits::Damageable,
};

const ENCOUNTER_COUNT: usize = 4;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GamePhase {
    Combat,
    Camp,
    Won,
    Lost,
    Escaped,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlayerAction {
    Attack,
    UsePotion(String),
    Run,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GameEvent {
    Attack {
        attacker: String,
        target: String,
        damage: i32,
    },
    Healed {
        target: String,
        amount: i32,
    },
    EnemyDefeated {
        name: String,
        reward: i32,
    },
    PlayerDefeated,
    Rested {
        amount: i32,
    },
    Bought {
        name: String,
        cost: i32,
    },
    EncounterStarted {
        name: String,
        is_boss: bool,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GameError {
    WrongPhase,
    NoSuchItem,
    NotEnoughGold,
    ItemUnavailable,
    AlreadyRested,
    PlayerAtFullHealth,
    WrongItemType,
}

impl std::fmt::Display for GameError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let message = match self {
            GameError::WrongPhase => "That action is not available right now",
            GameError::NoSuchItem => "Item not found",
            GameError::NotEnoughGold => "Not enough gold",
            GameError::ItemUnavailable => "Item is no longer available",
            GameError::AlreadyRested => "You have already rested at this camp",
            GameError::PlayerAtFullHealth => "You are already at full health",
            GameError::WrongItemType => "This item cannot be used for that action",
        };
        formatter.write_str(message)
    }
}

impl std::error::Error for GameError {}

pub struct Game {
    player: Player,
    enemy: Enemy,
    encounter_index: usize,
    phase: GamePhase,
    shop: Shop,
    rested_at_camp: bool,
}

impl Game {
    pub fn new(player_name: impl Into<String>) -> Self {
        let mut player = Player::new(player_name.into(), 100, 14, 45);
        player.add_item("Worn sword".to_string(), ItemType::Sword(5), 0);
        player.add_item("Leather armor".to_string(), ItemType::Armor(2), 0);
        player.add_item("Healing potion".to_string(), ItemType::Potion(35), 0);
        player
            .equip_item("Worn sword")
            .expect("starting sword exists in inventory");
        player
            .equip_item("Leather armor")
            .expect("starting armor exists in inventory");

        let mut shop = Shop::new();
        shop.add_item(Item {
            name: "Steel sword".to_string(),
            item_type: ItemType::Sword(10),
            item_cost: 30,
        });
        shop.add_item(Item {
            name: "Chainmail".to_string(),
            item_type: ItemType::Armor(4),
            item_cost: 25,
        });
        shop.add_item(Item {
            name: "Healing potion".to_string(),
            item_type: ItemType::Potion(35),
            item_cost: 12,
        });

        Self {
            player,
            enemy: encounter(0),
            encounter_index: 0,
            phase: GamePhase::Combat,
            shop,
            rested_at_camp: false,
        }
    }

    pub fn player(&self) -> &Player {
        &self.player
    }

    pub fn enemy(&self) -> &Enemy {
        &self.enemy
    }

    pub fn phase(&self) -> GamePhase {
        self.phase
    }

    pub fn encounter_number(&self) -> usize {
        self.encounter_index + 1
    }

    pub fn encounter_count(&self) -> usize {
        ENCOUNTER_COUNT
    }

    pub fn shop_items(&self) -> &[Item] {
        self.shop.items()
    }

    pub fn take_turn(&mut self, action: PlayerAction) -> Result<Vec<GameEvent>, GameError> {
        if self.phase != GamePhase::Combat {
            return Err(GameError::WrongPhase);
        }

        let mut events = Vec::new();
        match action {
            PlayerAction::Attack => {
                let player_name = self.player.get_name().to_owned();
                let enemy_name = self.enemy.name().to_owned();
                let hp_before = self.enemy.hp();
                battle::attack(&self.player, &mut self.enemy);
                events.push(GameEvent::Attack {
                    attacker: player_name,
                    target: enemy_name,
                    damage: hp_before - self.enemy.hp(),
                });
            }
            PlayerAction::UsePotion(name) => {
                let hp_before = self.player.get_hp();
                self.player.use_potion(&name).map_err(map_player_error)?;
                events.push(GameEvent::Healed {
                    target: self.player.get_name().to_owned(),
                    amount: self.player.get_hp() - hp_before,
                });
            }
            PlayerAction::Run => {
                self.phase = GamePhase::Escaped;
                return Ok(events);
            }
        }

        if self.enemy.hp() <= 0 {
            let reward = self.encounter_reward();
            let name = self.enemy.name().to_owned();
            self.player.add_gold(reward);
            events.push(GameEvent::EnemyDefeated { name, reward });
            if self.encounter_index + 1 == ENCOUNTER_COUNT {
                self.phase = GamePhase::Won;
            } else {
                self.phase = GamePhase::Camp;
                self.rested_at_camp = false;
            }
            return Ok(events);
        }

        let enemy_name = self.enemy.name().to_owned();
        let player_name = self.player.get_name().to_owned();
        let hp_before = self.player.get_hp();
        battle::attack(&self.enemy, &mut self.player);
        events.push(GameEvent::Attack {
            attacker: enemy_name,
            target: player_name,
            damage: hp_before - self.player.get_hp(),
        });
        if !self.player.is_alive() {
            self.phase = GamePhase::Lost;
            events.push(GameEvent::PlayerDefeated);
        }
        Ok(events)
    }

    pub fn rest(&mut self) -> Result<GameEvent, GameError> {
        if self.phase != GamePhase::Camp {
            return Err(GameError::WrongPhase);
        }
        if self.rested_at_camp {
            return Err(GameError::AlreadyRested);
        }
        let hp_before = self.player.get_hp();
        self.player.heal(35);
        self.rested_at_camp = true;
        Ok(GameEvent::Rested {
            amount: self.player.get_hp() - hp_before,
        })
    }

    pub fn buy_item(&mut self, name: &str) -> Result<GameEvent, GameError> {
        if self.phase != GamePhase::Camp {
            return Err(GameError::WrongPhase);
        }
        let cost = self.shop.get_item_cost(name).ok_or(GameError::NoSuchItem)?;
        self.player
            .buy_item(&mut self.shop, name)
            .map_err(map_player_error)?;
        Ok(GameEvent::Bought {
            name: name.to_owned(),
            cost,
        })
    }

    pub fn equip_item(&mut self, name: &str) -> Result<(), GameError> {
        if self.phase != GamePhase::Camp {
            return Err(GameError::WrongPhase);
        }
        self.player.equip_item(name).map_err(map_player_error)
    }

    pub fn continue_dungeon(&mut self) -> Result<GameEvent, GameError> {
        if self.phase != GamePhase::Camp {
            return Err(GameError::WrongPhase);
        }
        self.encounter_index += 1;
        self.enemy = encounter(self.encounter_index);
        self.phase = GamePhase::Combat;
        let name = self.enemy.name().to_owned();
        let is_boss = self.enemy.is_boss();
        Ok(GameEvent::EncounterStarted { name, is_boss })
    }

    fn encounter_reward(&self) -> i32 {
        match self.encounter_index {
            0 => 15,
            1 => 25,
            2 => 35,
            _ => 0,
        }
    }
}

fn map_player_error(error: PlayerError) -> GameError {
    match error {
        PlayerError::ItemNotFound => GameError::NoSuchItem,
        PlayerError::NotEnoughGold => GameError::NotEnoughGold,
        PlayerError::ItemUnavailable => GameError::ItemUnavailable,
        PlayerError::WrongItemType => GameError::WrongItemType,
        PlayerError::FullHealth => GameError::PlayerAtFullHealth,
    }
}

fn encounter(index: usize) -> Enemy {
    match index {
        0 => Enemy::new("Goblin".to_string(), 45, 9),
        1 => Enemy::new("Orc".to_string(), 75, 12),
        2 => Enemy::new("Demon".to_string(), 100, 15),
        _ => Enemy::new_boss("Dungeon Warden".to_string(), 150, 18),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_game() -> Game {
        let mut game = Game::new("Tester");
        game.player = Player::new("Tester".to_string(), 5_000, 20, 45);
        game.player
            .add_item("Healing potion".to_string(), ItemType::Potion(35), 0);
        game.enemy = Enemy::new("Training dummy".to_string(), 500, 1);
        game
    }

    #[test]
    fn winning_all_fights_clears_the_dungeon() {
        let mut game = Game::new("Tester");
        game.player = Player::new("Tester".to_string(), 100_000, 1_000, 45);
        let mut saw_boss = false;
        while game.phase() != GamePhase::Won {
            match game.phase() {
                GamePhase::Combat => {
                    saw_boss |= game.enemy().is_boss();
                    game.take_turn(PlayerAction::Attack).unwrap();
                }
                GamePhase::Camp => {
                    game.continue_dungeon().unwrap();
                }
                phase => panic!("unexpected game phase: {phase:?}"),
            }
        }
        assert!(saw_boss);
        assert_eq!(game.encounter_number(), game.encounter_count());
        assert_eq!(game.player().get_gold_value(), 120);
    }

    #[test]
    fn buying_an_item_requires_a_camp_and_sufficient_gold() {
        let mut game = test_game();
        assert_eq!(game.buy_item("Steel sword"), Err(GameError::WrongPhase));

        while game.phase() == GamePhase::Combat {
            game.take_turn(PlayerAction::Attack).unwrap();
        }
        assert!(game.buy_item("Steel sword").is_ok());
        assert!(game.buy_item("Healing potion").is_ok());
        assert_eq!(game.buy_item("Chainmail"), Err(GameError::NotEnoughGold));
    }

    #[test]
    fn using_a_potion_consumes_it_and_heals_the_player() {
        let mut game = test_game();
        while game.player().get_hp() == game.player().get_max_hp() {
            game.take_turn(PlayerAction::Attack).unwrap();
        }
        let potions_before = game.player().items().len();
        let events = game
            .take_turn(PlayerAction::UsePotion("Healing potion".to_string()))
            .unwrap();
        assert!(events.iter().any(|event| matches!(
            event,
            GameEvent::Healed { amount, .. } if *amount > 0
        )));
        assert_eq!(game.player().items().len(), potions_before - 1);
        assert!(
            events
                .iter()
                .any(|event| matches!(event, GameEvent::Healed { .. }))
        );
    }
}
