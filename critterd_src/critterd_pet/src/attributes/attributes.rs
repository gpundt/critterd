// attributes/mod.rs

use super::moods::Mood;
use crate::attributes::types::{CritterElement, CritterType};

#[derive(Debug)]
pub struct Attributes {
    pub critter_type: CritterType,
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
    pub critter_element: CritterElement,
    pub idle: bool,
    pub is_alive: bool,
}

impl Attributes {
    pub fn change_name(&mut self, new_name: String) {
        self.name = new_name;
    }

    // ──── Health ───────────────────────────────
    pub fn gain_health(&mut self, amount: u64) {
        self.current_health = self
            .current_health
            .saturating_add(amount)
            .min(self.max_health);
        self.sync_alive();
    }

    pub fn lose_health(&mut self, amount: u64) {
        self.current_health = self.current_health.saturating_sub(amount);
        self.sync_alive();
    }

    pub fn gain_max_health(&mut self, amount: u64) {
        self.max_health = self.max_health.saturating_add(amount);
    }

    pub fn lose_max_health(&mut self, amount: u64) {
        self.max_health = self.max_health.saturating_sub(amount);
        self.current_health = self.current_health.min(self.max_health);
        self.sync_alive();
    }

    // ──── Happiness ───────────────────────────────
    pub fn gain_happiness(&mut self, amount: u64) {
        self.current_happiness = self
            .current_happiness
            .saturating_add(amount)
            .min(self.max_happiness);
    }

    pub fn lose_happiness(&mut self, amount: u64) {
        self.current_happiness = self.current_happiness.saturating_sub(amount);
    }

    pub fn gain_max_happiness(&mut self, amount: u64) {
        self.max_happiness = self.max_happiness.saturating_add(amount);
    }

    pub fn lose_max_happiness(&mut self, amount: u64) {
        self.max_happiness = self.max_happiness.saturating_sub(amount);
        self.current_happiness = self.current_happiness.min(self.max_happiness);
    }

    // ──── Scare ───────────────────────────────
    pub fn gain_scare(&mut self, amount: u64) {
        self.current_scare = self
            .current_scare
            .saturating_add(amount)
            .min(self.max_scare);
    }

    pub fn lose_scare(&mut self, amount: u64) {
        self.current_scare = self.current_scare.saturating_sub(amount);
    }

    pub fn gain_max_scare(&mut self, amount: u64) {
        self.max_scare = self.max_scare.saturating_add(amount);
    }

    pub fn lose_max_scare(&mut self, amount: u64) {
        self.max_scare = self.max_scare.saturating_sub(amount);
        self.current_scare = self.current_scare.min(self.max_scare);
    }

    // ──── Surprise ───────────────────────────────
    pub fn gain_surprise(&mut self, amount: u64) {
        self.current_surprise = self
            .current_surprise
            .saturating_add(amount)
            .min(self.max_surprise);
    }

    pub fn lose_surprise(&mut self, amount: u64) {
        self.current_surprise = self.current_surprise.saturating_sub(amount);
    }

    pub fn gain_max_surprise(&mut self, amount: u64) {
        self.max_surprise = self.max_surprise.saturating_add(amount);
    }

    pub fn lose_max_surprise(&mut self, amount: u64) {
        self.max_surprise = self.max_surprise.saturating_sub(amount);
        self.current_surprise = self.current_surprise.min(self.max_surprise);
    }

    // ──── Hunger ───────────────────────────────
    pub fn gain_hunger(&mut self, amount: u64) {
        self.current_hunger = self
            .current_hunger
            .saturating_add(amount)
            .min(self.max_hunger);
    }

    pub fn lose_hunger(&mut self, amount: u64) {
        self.current_hunger = self.current_hunger.saturating_sub(amount);
    }

    pub fn gain_max_hunger(&mut self, amount: u64) {
        self.max_hunger = self.max_hunger.saturating_add(amount);
    }

    pub fn lose_max_hunger(&mut self, amount: u64) {
        self.max_hunger = self.max_hunger.saturating_sub(amount);
        self.current_hunger = self.current_hunger.min(self.max_hunger);
    }

    // ──── Attack ───────────────────────────────
    pub fn gain_attack(&mut self, amount: u64) {
        self.current_attack = self
            .current_attack
            .saturating_add(amount)
            .min(self.max_attack);
    }

    pub fn lose_attack(&mut self, amount: u64) {
        self.current_attack = self.current_attack.saturating_sub(amount);
    }

    pub fn gain_max_attack(&mut self, amount: u64) {
        self.max_attack = self.max_attack.saturating_add(amount);
    }

    pub fn lose_max_attack(&mut self, amount: u64) {
        self.max_attack = self.max_attack.saturating_sub(amount);
        self.current_attack = self.current_attack.min(self.max_attack);
    }

    // ──── Defense ───────────────────────────────
    pub fn gain_defense(&mut self, amount: u64) {
        self.current_defense = self
            .current_defense
            .saturating_add(amount)
            .min(self.max_defense);
    }

    pub fn lose_defense(&mut self, amount: u64) {
        self.current_defense = self.current_defense.saturating_sub(amount);
    }

    pub fn gain_max_defense(&mut self, amount: u64) {
        self.max_defense = self.max_defense.saturating_add(amount);
    }

    pub fn lose_max_defense(&mut self, amount: u64) {
        self.max_defense = self.max_defense.saturating_sub(amount);
        self.current_defense = self.current_defense.min(self.max_defense);
    }

    // ──── Speed ───────────────────────────────
    pub fn gain_speed(&mut self, amount: u64) {
        self.current_speed = self
            .current_speed
            .saturating_add(amount)
            .min(self.max_speed);
    }

    pub fn lose_speed(&mut self, amount: u64) {
        self.current_speed = self.current_speed.saturating_sub(amount);
    }

    pub fn gain_max_speed(&mut self, amount: u64) {
        self.max_speed = self.max_speed.saturating_add(amount);
    }

    pub fn lose_max_speed(&mut self, amount: u64) {
        self.max_speed = self.max_speed.saturating_sub(amount);
        self.current_speed = self.current_speed.min(self.max_speed);
    }

    // ──── Age ───────────────────────────────
    pub fn gain_age(&mut self, amount: u64) {
        self.age = self.age.saturating_add(amount);
    }

    pub fn lose_age(&mut self, amount: u64) {
        self.age = self.age.saturating_sub(amount);
    }

    // ──── Weight ───────────────────────────────
    pub fn gain_weight(&mut self, amount: u64) {
        self.weight_lbs = self.weight_lbs.saturating_add(amount);
    }

    pub fn lose_weight(&mut self, amount: u64) {
        self.weight_lbs = self.weight_lbs.saturating_sub(amount);
    }

    // ──── Private Helpers ───────────────────────────────
    fn sync_alive(&mut self) {
        self.is_alive = self.current_health > 0;
    }
}
