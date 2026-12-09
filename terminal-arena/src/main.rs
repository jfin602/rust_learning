use rand::{Rng, RngExt};
struct Combatant {
    name: String,
    health: i32,
    max_health: i32,
    attack: i32,
    defense: i32,
}

impl Combatant {
    fn take_damage(&mut self, dmg: i32) {
        self.health -= dmg;
        println!("    {} takes {} dmg!\n", self.name, dmg);
    }

    fn perform_attack(&self, target: &mut Combatant) {
        let mut rng = rand::rng();
        let roll: i32 = rng.random_range(-3..=3);
        target.take_damage(1.max((self.attack + roll) - target.defense));
    }

    fn describe(&self) {
        println!(
            "{}: {} HP\n[A{}/D{}/MAX{}]\n",
            self.name, self.health, self.attack, self.defense, self.max_health
        )
    }
}

struct Player {
    combatant: Combatant,
    experience: i32,
    level: i32,
}

struct Enemy {
    combatant: Combatant,
    xp_reward: i32,
}

fn main() {
    let mut player: Player = Player {
        combatant: Combatant {
            name: String::from("Warrior"),
            health: 64,
            max_health: 64,
            attack: 4,
            defense: 2,
        },
        experience: 0,
        level: 1,
    };

    let mut enemy: Enemy = Enemy {
        combatant: Combatant {
            name: String::from("Goblin"),
            health: 64,
            max_health: 64,
            attack: 2,
            defense: 2,
        },
        xp_reward: 100,
    };

    println!("====Terminal Arena====");
    player.combatant.describe();
    enemy.combatant.describe();
    player.combatant.perform_attack(&mut enemy.combatant);
    enemy.combatant.describe();
}
