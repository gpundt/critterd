use crate::attributes::attributes::Attributes;
// Defines required methods for all Critters

pub trait Critter: std::fmt::Debug + std::fmt::Display {
    fn face(&self) -> String;

    // Method to create a new instance of the critter
    fn new(name: String, max_health: u64, weight_lbs: u64) -> Self
    where
        Self: Sized;

    // Method to get the width of the critter
    fn width(&self) -> usize;

    // Method to get the height of the critter
    fn height(&self) -> usize;

    // Method to render this individual critter
    fn render(&mut self);
    fn update(&mut self);

    fn attributes(&self) -> &Attributes;
    fn attributes_mut(&mut self) -> &mut Attributes;
    fn change_name(&mut self, new_name: String) {
        self.attributes_mut().change_name(new_name);
    }

    fn eat(&mut self) {
        self.attributes_mut().lose_hunger(10);
    }
    fn play(&mut self) {
        self.attributes_mut().gain_happiness(10);
    }
}
