use std::fmt;
use crate::attributes::{
    attributes::Attributes,
    moods::Mood,
    types::Type,
};

pub struct Jellyfish {
    pub body: String,
    pub legs: String,
    pub attributes: Attributes,
}

impl fmt::Display for Jellyfish {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}\n{}", self.body, self.legs)
    }
}

impl Jellyfish {
    pub fn new(name: String, health: u64, weight_lbs: u64) -> Self {
        Self {
            body: String::from(" _._\n(XXX)"),
            legs: String::from("(J)|J"),
            attributes: Attributes {
                name: name,
                age: 1,
                health: health,
                weight_lbs: weight_lbs,
                happiness: 1.0,
                scare: 0.0,
                surprise: 0.0,
                hunger: 1.0,
                mood: Mood::Happy,
                attack: 10,
                defense: 3,
                speed: 5,
                critter_type: Type::Water,
                idle: true,
            }
        }
    }

    pub fn width(&self) -> usize {
        [&self.body, &self.legs]
            .into_iter()
            .flat_map(|field| field.lines())
            .map(|line| line.chars().count())
            .max()
            .unwrap_or(0)
    }

    pub fn height(&self) -> usize {
        self.body.lines().count() + self.legs.lines().count()
    }

    pub fn move_legs(&mut self) {
        self.legs = self.legs
            .chars()
            .map(|c| translate_character(c))
            .collect();
    }

    pub fn face(&self) -> String {
        match self.attributes.mood {
            Mood::Happy => "^v^".to_string(),
            Mood::Annoyed => "-.-".to_string(),
            Mood::Sad => ">.<".to_string(),
            Mood::Angry => "oVo".to_string(),
            Mood::Scared => "0.0".to_string(),
            Mood::Hungry => "u.u".to_string(),
            Mood::Surprised => "*.*".to_string(),
        }
    }

    pub fn render(&self) {
        println!("{}", self.body.replace("XXX", &self.face()));
        println!("{}", self.legs);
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
        _ => c
    }
}