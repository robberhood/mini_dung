use std::io::{self, Write};

use crate::{
    game::{Game, GameEvent, GamePhase, PlayerAction},
    item::ItemType,
};

pub fn run() -> io::Result<()> {
    let mut game = Game::new("Adventurer");
    println!("=== Mini Dungeon ===");
    println!("Defeat three monsters and the dungeon warden. Type q to quit.\n");

    loop {
        match game.phase() {
            GamePhase::Combat if !combat_menu(&mut game)? => return Ok(()),
            GamePhase::Camp if !camp_menu(&mut game)? => return Ok(()),
            GamePhase::Combat | GamePhase::Camp => {}
            GamePhase::Won => {
                println!(
                    "\nYou cleared the dungeon! Final gold: {}",
                    game.player().get_gold_value()
                );
                return Ok(());
            }
            GamePhase::Lost => {
                println!("\nYou were defeated in the dungeon. Better luck next time.");
                return Ok(());
            }
            GamePhase::Escaped => {
                println!(
                    "\nYou escaped the dungeon with {} gold.",
                    game.player().get_gold_value()
                );
                return Ok(());
            }
        }
    }
}

fn combat_menu(game: &mut Game) -> io::Result<bool> {
    println!(
        "\n--- Encounter {}/{} ---",
        game.encounter_number(),
        game.encounter_count()
    );
    show_stats(game);
    println!(
        "Enemy: {} — {}/{} HP{}",
        game.enemy().name(),
        game.enemy().hp(),
        game.enemy().max_hp(),
        if game.enemy().is_boss() {
            " (boss)"
        } else {
            ""
        }
    );
    println!("a: attack | p <potion name>: use potion | i: inventory | q: quit");

    let Some(command) = read_command("> ")? else {
        return Ok(false);
    };
    if command == "q" {
        return Ok(false);
    }
    if command == "i" {
        show_inventory(game);
        return Ok(true);
    }

    let action = match command.as_str() {
        "a" => Some(PlayerAction::Attack),
        _ => command
            .strip_prefix("p ")
            .map(|name| PlayerAction::UsePotion(name.trim().to_owned())),
    };

    if let Some(action) = action {
        match game.take_turn(action) {
            Ok(events) => show_events(&events),
            Err(error) => println!("{error}"),
        }
    } else {
        println!("Unknown command.");
    }
    Ok(true)
}

fn camp_menu(game: &mut Game) -> io::Result<bool> {
    println!(
        "\n--- Camp before encounter {}/{} ---",
        game.encounter_number() + 1,
        game.encounter_count()
    );
    show_stats(game);
    println!(
        "r: rest once | s: shop | b <item>: buy | e <item>: equip | i: inventory | c: continue | q: quit"
    );

    let Some(command) = read_command("> ")? else {
        return Ok(false);
    };
    if command == "q" {
        return Ok(false);
    }
    if command == "i" {
        show_inventory(game);
    } else if command == "s" {
        show_shop(game);
    } else if command == "r" {
        match game.rest() {
            Ok(event) => show_events(&[event]),
            Err(error) => println!("{error}"),
        }
    } else if command == "c" {
        match game.continue_dungeon() {
            Ok(event) => show_events(&[event]),
            Err(error) => println!("{error}"),
        }
    } else if let Some(name) = command.strip_prefix("b ") {
        match game.buy_item(name.trim()) {
            Ok(event) => show_events(&[event]),
            Err(error) => {
                println!("{error}");
                show_shop(game);
            }
        }
    } else if let Some(name) = command.strip_prefix("e ") {
        match game.equip_item(name.trim()) {
            Ok(()) => println!("Equipped {name}."),
            Err(error) => println!("{error}"),
        }
    } else {
        println!("Unknown command. Type s to see the shop.");
    }
    Ok(true)
}

fn read_command(prompt: &str) -> io::Result<Option<String>> {
    print!("{prompt}");
    io::stdout().flush()?;
    let mut input = String::new();
    if io::stdin().read_line(&mut input)? == 0 {
        return Ok(None);
    }
    Ok(Some(input.trim().to_owned()))
}

fn show_stats(game: &Game) {
    let player = game.player();
    println!(
        "{} — {}/{} HP, {} damage, {} armor, {} gold",
        player.get_name(),
        player.get_hp(),
        player.get_max_hp(),
        player.get_damage(),
        player.get_armor(),
        player.get_gold_value()
    );
}

fn show_inventory(game: &Game) {
    let items = game.player().items();
    if items.is_empty() {
        println!("Inventory is empty.");
        return;
    }
    println!("Inventory:");
    for item in items {
        let detail = match item.item_type {
            ItemType::Potion(amount) => format!("heals {amount} HP"),
            ItemType::Sword(damage) => format!("+{damage} damage"),
            ItemType::Armor(armor) => format!("blocks {armor} damage"),
        };
        let equipped = if game.player().is_equipped(&item.name) {
            " (equipped)"
        } else {
            ""
        };
        println!("- {}: {}{}", item.name, detail, equipped);
    }
}

fn show_shop(game: &Game) {
    println!("Shop:");
    for item in game.shop_items() {
        let detail = match item.item_type {
            ItemType::Potion(amount) => format!("heals {amount} HP"),
            ItemType::Sword(damage) => format!("+{damage} damage"),
            ItemType::Armor(armor) => format!("blocks {armor} damage"),
        };
        println!("- {}: {} ({} gold)", item.name, detail, item.item_cost);
    }
    println!("Use `b <item name>` to buy.");
}

fn show_events(events: &[GameEvent]) {
    for event in events {
        match event {
            GameEvent::Attack {
                attacker,
                target,
                damage,
            } => println!("{attacker} hits {target} for {damage} damage."),
            GameEvent::Healed { target, amount } => println!("{target} restores {amount} HP."),
            GameEvent::EnemyDefeated { name, reward } => {
                println!("{name} defeated! You found {reward} gold.")
            }
            GameEvent::PlayerDefeated => println!("You have fallen."),
            GameEvent::Rested { amount } => println!("You recover {amount} HP."),
            GameEvent::Bought { name, cost } => println!("Bought {name} for {cost} gold."),
            GameEvent::EncounterStarted { name, is_boss } => {
                if *is_boss {
                    println!("The final battle begins: {name}!");
                } else {
                    println!("A new enemy appears: {name}.");
                }
            }
        }
    }
}
