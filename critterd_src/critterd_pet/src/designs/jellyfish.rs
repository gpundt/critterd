use std::fmt;

pub struct Jellyfish {
    body: String,
    legs: String,
    idle: bool,
}

impl fmt::Display for Jellyfish {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}{}", self.body, self.legs)
    }
}

impl Jellyfish {
    pub fn new() -> Self {
        Self {
            body: String::from(" _._\n(_,_)"),
            legs: String::from("\n(\\)?\\"),
            idle: true,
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

}

fn translate_character(c: char) -> char {
    match c {
        '(' => '\\',
        '\\' => ')',
        ')' => '?',
        '?' => '/',
        '/' => '!',
        '!' => '(',
        _ => c
    }
}