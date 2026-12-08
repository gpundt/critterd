use critterd_pet::designs::{
    jellyfish::Jellyfish,
    moods::Mood,
};
use std::{thread, time::Duration};

fn main() {
    let mut jellyfish = Jellyfish::new();
    let mut counter = 0;

    loop {
        // Clear terminal and move cursor to top-left
        print!("\x1B[2J\x1B[1;1H");

        jellyfish.render();

        jellyfish.move_legs();
        println!(
            "Width: {}, Height: {}",
            jellyfish.width(),
            jellyfish.height(),
        );
        println!("{}", counter);

        thread::sleep(Duration::from_millis(100));

        match counter {
            0..=50   => {jellyfish.mood = Mood::Sad},
            50..=100 => {jellyfish.mood = Mood::Angry},
            100..=150 => {jellyfish.mood = Mood::Hungry},
            150..=200 => {jellyfish.mood = Mood::Annoyed},
            200..=250 => {jellyfish.mood = Mood::Scared},
            250..=300 => {jellyfish.mood = Mood::Surprised},
            _ => {},
        }

        counter += 1
    }
}
