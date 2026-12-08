use super::moods::Mood;
use super::types::Type;

pub struct Attributes {
    pub name: String,
    pub age: u64,
    pub health: u64,
    pub weight_lbs: u64,
    pub happiness: f64,
    pub scare: f64,
    pub surprise: f64,
    pub hunger: f64,
    pub mood: Mood,
    pub attack: u64,
    pub defense: u64,
    pub speed: u64,
    pub critter_type: Type,
    pub idle: bool,
}