use crate::attributes::{
    attributes::Attributes,
    moods::Mood,
    types::{CritterElement, CritterType},
};
use crate::critter::critter::Critter;
use std::fmt;

#[derive(Debug)]
pub struct Jellyfish {
    pub body: String,
    pub legs: String,
    attributes: Attributes,
}

impl fmt::Display for Jellyfish {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}\n{}",
            self.body.replace("XXX", &self.face()),
            self.legs
        )
    }
}

impl Jellyfish {
    pub fn move_legs(&mut self) {
        if self.attributes.is_alive {
            self.legs = self.legs.chars().map(|c| translate_character(c)).collect();
        } else {
            self.legs = String::from("/|/\\)")
        }
    }
}

impl Critter for Jellyfish {
    fn new(name: String, max_health: u64, weight_lbs: u64) -> Self {
        Self {
            body: String::from(" _._\n(XXX)"),
            legs: String::from("(J)|J"),
            attributes: Attributes {
                critter_type: CritterType::Jellyfish,
                name: name,
                age: 1,
                max_health: max_health,
                current_health: max_health,
                weight_lbs: weight_lbs,
                max_happiness: 100,
                current_happiness: 100,
                max_scare: 100,
                current_scare: 100,
                max_surprise: 100,
                current_surprise: 100,
                max_hunger: 150,
                current_hunger: 150,
                mood: Mood::Happy,
                max_attack: 10,
                current_attack: 10,
                max_defense: 3,
                current_defense: 3,
                max_speed: 5,
                current_speed: 5,
                critter_element: CritterElement::Water,
                idle: true,
                is_alive: true,
            },
        }
    }

    fn attributes(&self) -> &Attributes {
        &self.attributes
    }

    fn attributes_mut(&mut self) -> &mut Attributes {
        &mut self.attributes
    }

    fn width(&self) -> usize {
        [&self.body, &self.legs]
            .into_iter()
            .flat_map(|field| field.lines())
            .map(|line| line.chars().count())
            .max()
            .unwrap_or(0)
    }

    fn height(&self) -> usize {
        self.body.lines().count() + self.legs.lines().count()
    }

    fn face(&self) -> String {
        if !self.attributes.is_alive {
            return "X.X".to_string();
        }

        match self.attributes.mood {
            Mood::Happy => "^v^".to_string(),
            Mood::Annoyed => "-.-".to_string(),
            Mood::Sad => ">.<".to_string(),
            Mood::Angry => ".V.".to_string(),
            Mood::Scared => "0.0".to_string(),
            Mood::Hungry => "u.u".to_string(),
            Mood::Surprised => "*.*".to_string(),
        }
    }

    fn render(&mut self) {
        self.move_legs();
        println!("{}", self.body.replace("XXX", &self.face()));
        println!("{}", self.legs);
    }

    fn update(&mut self) {
        self.move_legs();
    }
}

fn translate_character(c: char) -> char {
    match c {
        '|' => '/',
        '/' => ')',
        ')' => 'J',
        'J' => '(',
        '(' => '\\',
        '\\' => '|',
        _ => c,
    }
}
