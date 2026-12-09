mod app;
mod world;

use app::app::{App, AppMode};
use critterd_pet::attributes::moods::Mood;
use critterd_pet::critter::critter::Critter;
use critterd_pet::designs::jellyfish::Jellyfish;
use std::{thread, time::Duration};
use world::world::{World, WorldType};

#[tokio::main]
async fn main() {
    let mut jellyfish1 = Jellyfish::new("Jelly".to_string(), 100, 10);
    let mut jellyfish2 = Jellyfish::new("Jelly".to_string(), 100, 10);

    let mut terminal = ratatui::init();
    let mut app = App::new(AppMode::Interactive, World::new(WorldType::Ocean));
    app.add_critter(Box::new(jellyfish1));
    app.add_critter(Box::new(jellyfish2));

    let _ = app.run(&mut terminal, 100).await;
    ratatui::restore();

    // let mut counter = 0;
    // loop {
    //     // Clear terminal and move cursor to top-left
    //     print!("\x1B[2J\x1B[1;1H");

    //     jellyfish.render();

    //     jellyfish.move_legs();
    //     println!(
    //         "Width: {}, Height: {}",
    //         jellyfish.width(),
    //         jellyfish.height(),
    //     );

    //     thread::sleep(Duration::from_millis(100));

    //     match counter {
    //         0..=50 => jellyfish.attributes_mut().mood = Mood::Sad,
    //         50..=100 => jellyfish.attributes_mut().mood = Mood::Angry,
    //         100..=150 => jellyfish.attributes_mut().mood = Mood::Hungry,
    //         150..=200 => jellyfish.attributes_mut().mood = Mood::Annoyed,
    //         200..=250 => jellyfish.attributes_mut().mood = Mood::Scared,
    //         250..=300 => jellyfish.attributes_mut().mood = Mood::Surprised,
    //         _ => jellyfish.attributes_mut().lose_health(5000),
    //     }

    //     counter += 1
    // }
}
