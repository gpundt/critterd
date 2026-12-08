use critterd_pet::designs::jellyfish::Jellyfish;
use std::{thread, time::Duration};

fn main() {
    let mut jellyfish = Jellyfish::new();

    loop {
        // Clear terminal and move cursor to top-left
        print!("\x1B[2J\x1B[1;1H");

        println!("{}", jellyfish);

        jellyfish.move_legs();
        println!(
            "Width: {}, Height: {}",
            jellyfish.width(),
            jellyfish.height(),
        );

        thread::sleep(Duration::from_millis(100));
    }
}
