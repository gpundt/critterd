// attributes/mod.rs

use crate::attributes::moods::Mood;
use crate::attributes::types::{AttributeType, CritterType}; // ← fixed import

pub struct Attributes {
    pub name: String,
    pub age: u64,
    pub max_health: u64,
    pub current_health: u64,
    pub weight_lbs: u64,
    pub max_happiness: u64,
    pub current_happiness: u64,
    pub max_scare: u64,
    pub current_scare: u64,
    pub max_surprise: u64,
    pub current_surprise: u64,
    pub max_hunger: u64,
    pub current_hunger: u64,
    pub mood: Mood,
    pub max_attack: u64,
    pub current_attack: u64,
    pub max_defense: u64,
    pub current_defense: u64,
    pub max_speed: u64,
    pub current_speed: u64,
    pub critter_type: CritterType, // ← fixed type name
    pub idle: bool,
    pub is_alive: bool,
}

impl Attributes {
    pub fn change_name(&mut self, new_name: String) {
        self.name = new_name;
    }

    pub fn gain_attribute_value(&mut self, attribute: AttributeType, amount: u64) {
        match attribute {
            AttributeType::Age => self.age = self.age.saturating_add(amount),

            AttributeType::MaxHealth => {
                self.max_health = self.max_health.saturating_add(amount);
            }
            AttributeType::CurrentHealth => {
                self.current_health = self.current_health
                    .saturating_add(amount)
                    .min(self.max_health); // ← clamp to max
                self.sync_alive();
            }

            AttributeType::WeightLBS => {
                self.weight_lbs = self.weight_lbs.saturating_add(amount);
            }

            AttributeType::MaxHappiness => {
                self.max_happiness = self.max_happiness.saturating_add(amount);
            }
            AttributeType::CurrentHappiness => {
                self.current_happiness = self.current_happiness
                    .saturating_add(amount)
                    .min(self.max_happiness);
            }

            AttributeType::MaxScare => {
                self.max_scare = self.max_scare.saturating_add(amount);
            }
            AttributeType::CurrentScare => {
                self.current_scare = self.current_scare
                    .saturating_add(amount)
                    .min(self.max_scare);
            }

            AttributeType::MaxSurprise => {
                self.max_surprise = self.max_surprise.saturating_add(amount);
            }
            AttributeType::CurrentSurprise => {
                self.current_surprise = self.current_surprise
                    .saturating_add(amount)
                    .min(self.max_surprise);
            }

            AttributeType::MaxHunger => {
                self.max_hunger = self.max_hunger.saturating_add(amount);
            }
            AttributeType::CurrentHunger => {
                self.current_hunger = self.current_hunger
                    .saturating_add(amount)
                    .min(self.max_hunger);
            }

            AttributeType::MaxAttack => {
                self.max_attack = self.max_attack.saturating_add(amount);
            }
            AttributeType::CurrentAttack => {
                self.current_attack = self.current_attack
                    .saturating_add(amount)
                    .min(self.max_attack);
            }

            AttributeType::MaxDefense => {
                self.max_defense = self.max_defense.saturating_add(amount);
            }
            AttributeType::CurrentDefense => {
                self.current_defense = self.current_defense
                    .saturating_add(amount)
                    .min(self.max_defense);
            }

            AttributeType::MaxSpeed => {
                self.max_speed = self.max_speed.saturating_add(amount);
            }
            AttributeType::CurrentSpeed => {
                self.current_speed = self.current_speed
                    .saturating_add(amount)
                    .min(self.max_speed);
            }

            // Idle is a bool — not applicable to numeric gain/lose
            // Manipulate self.idle directly where needed
            AttributeType::Idle => {}
        }
    }

    pub fn lose_attribute_value(&mut self, attribute: AttributeType, amount: u64) {
        match attribute {
            AttributeType::Age => self.age = self.age.saturating_sub(amount),

            AttributeType::MaxHealth => {
                self.max_health = self.max_health.saturating_sub(amount);
                // If max drops below current, pull current down with it
                self.current_health = self.current_health.min(self.max_health);
                self.sync_alive();
            }
            AttributeType::CurrentHealth => {
                self.current_health = self.current_health.saturating_sub(amount);
                self.sync_alive();
            }

            AttributeType::WeightLBS => {
                self.weight_lbs = self.weight_lbs.saturating_sub(amount);
            }

            AttributeType::MaxHappiness => {
                self.max_happiness = self.max_happiness.saturating_sub(amount);
                self.current_happiness = self.current_happiness.min(self.max_happiness);
            }
            AttributeType::CurrentHappiness => {
                self.current_happiness = self.current_happiness.saturating_sub(amount);
            }

            AttributeType::MaxScare => {
                self.max_scare = self.max_scare.saturating_sub(amount);
                self.current_scare = self.current_scare.min(self.max_scare);
            }
            AttributeType::CurrentScare => {
                self.current_scare = self.current_scare.saturating_sub(amount);
            }

            AttributeType::MaxSurprise => {
                self.max_surprise = self.max_surprise.saturating_sub(amount);
                self.current_surprise = self.current_surprise.min(self.max_surprise);
            }
            AttributeType::CurrentSurprise => {
                self.current_surprise = self.current_surprise.saturating_sub(amount);
            }

            AttributeType::MaxHunger => {
                self.max_hunger = self.max_hunger.saturating_sub(amount);
                self.current_hunger = self.current_hunger.min(self.max_hunger);
            }
            AttributeType::CurrentHunger => {
                self.current_hunger = self.current_hunger.saturating_sub(amount);
            }

            AttributeType::MaxAttack => {
                self.max_attack = self.max_attack.saturating_sub(amount);
                self.current_attack = self.current_attack.min(self.max_attack);
            }
            AttributeType::CurrentAttack => {
                self.current_attack = self.current_attack.saturating_sub(amount);
            }

            AttributeType::MaxDefense => {
                self.max_defense = self.max_defense.saturating_sub(amount);
                self.current_defense = self.current_defense.min(self.max_defense);
            }
            AttributeType::CurrentDefense => {
                self.current_defense = self.current_defense.saturating_sub(amount);
            }

            AttributeType::MaxSpeed => {
                self.max_speed = self.max_speed.saturating_sub(amount);
                self.current_speed = self.current_speed.min(self.max_speed);
            }
            AttributeType::CurrentSpeed => {
                self.current_speed = self.current_speed.saturating_sub(amount);
            }

            AttributeType::Idle => {}
        }
    }

    // Keeps is_alive in sync with current_health automatically
    fn sync_alive(&mut self) {
        self.is_alive = self.current_health > 0;
    }
}
