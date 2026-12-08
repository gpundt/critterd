use std::fmt;



pub struct Jellyfish {
    pub body: String,
    pub legs: String,
    pub idle: bool,
}

impl fmt::Display for Jellyfish {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}\n{}", self.body, self.legs)
    }
}

impl Jellyfish {
    pub fn new() -> Self {
        Self {
            body: String::from(" _._\n(^,^)"),
            legs: String::from("(J)|J"),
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
        '|' => '/',
        '/' => ')',
        ')' => 'J',
        'J' => '(',
        '(' => '\\',
        '\\' => '|',
        _ => c
    }
}