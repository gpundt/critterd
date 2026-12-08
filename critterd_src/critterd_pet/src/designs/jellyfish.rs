use std::fmt;
use super::moods::Mood;

pub struct Jellyfish {
    pub body: String,
    pub legs: String,
    pub idle: bool,
    pub mood: Mood
}

impl fmt::Display for Jellyfish {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}\n{}", self.body, self.legs)
    }
}

impl Jellyfish {
    pub fn new() -> Self {
        Self {
            body: String::from(" _._\n(XXX)"),
            legs: String::from("(J)|J"),
            idle: true,
            mood: Mood::Happy,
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
        match self.mood {
            Mood::Happy => "^v^".to_string(),
            Mood::Sad => ">.<".to_string(),
            Mood::Angry => ".V.".to_string(),
            Mood::Hungry => "u.u".to_string(),
            Mood::Annoyed => "-.-".to_string(),
            Mood::Scared => "0.0".to_string(),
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